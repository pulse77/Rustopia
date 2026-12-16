# Windows 2.994 login and authentication flow

> Historical 2.994 scope. See the [Windows 5.62 roadmap](../next-client-milestones.md) for current priorities.

See [Google sign-in](google-login.md) for the WebView2 OAuth flow.

See the [5.62 connection milestone and remaining gameplay gaps](5.62-connection-milestone.md) for the December 2026 silent-mode result.

This report documents what the supplied Windows client does from the Online
menu's Connect button through an authenticated session, and what the Rust
reconstruction now implements and validates against the supplied private
GrowID fixture. Windows 2.994 remains the behavior authority. The Rust client
in `client/` is the implementation being extended; a server rewrite is
not in scope.

Evidence classes are labelled below:

- **Recovered** — Windows decompilation/assembly, or request bytes observed from
  the native runtime at the loopback boundary.
- **Observed** — native or reconstructed traffic captured through the supplied
  fixture logger, with credentials/tokens redacted.
- **Rewrite policy** — an explicit implementation choice where the native rule
  is unknown; it is not presented as native behavior.

Related material: [server connection research](../server-connection-research.md),
[GrowID recovery](../growid/README.md), [GrowID static callbacks](../growid/static-callbacks.md),
[title save recovery](../title-save.md), the
[5.62 sign-in capture report](../../archive/5.59/5.59-packets/20261213T130214163Z-pid23456/README.md),
the [5.62 authentication knowledge transfer](5.62-authentication-knowledge-transfer.md),
the [5.62 authentication implementation milestone](5.62-auth-implementation.md),
the [native 5.62 login baseline](native-5.62-baseline.md), and the
[verified official Grow ID token probe](official-auth-divergence.md).

## 1. From typing credentials to Connect

The Online menu is save-backed. Credential records are read from the native
VariantDB (`%LOCALAPPDATA%\Growtopia\save.dat`):

| Record | Meaning |
| --- | --- |
| `name` | display/requested name |
| `tankid_checkbox` | "I have a GrowID" flag |
| `tankid_name` | GrowID name |
| `tankid_password`, `pass_update`, `tankid_password_chk{,2}` | machine-bound secure password (see §2) |

Pressing Connect runs the recovered chain (static VAs at image base
`0x140000000`):

1. `OnlineMenuOnConnect` `14020f64c` disables the menu buttons, saves the menu
   settings (`14020ee5c`), slides the menu out (500 ms), clears a client flag
   and calls `InitConnection`.
2. `InitConnection` `1402c3c54` creates an HTTP component and posts endpoint
   discovery (`version`, `platform`, `protocol` = 63) to
   `growtopia/server_data.php`. The normal host is `growtopia1.com`; an
   alternate `growtopia2.com` exists behind a flag. Invocation is delayed about
   1000 ms.
3. `ServerInfoHTTPFinish` `1402c5d04` parses the pipe-separated response keys
   `server`, `port`, `maint`, `type`, `beta_server`, `beta_port`, `beta_maint`,
   `beta_type`, `meta`, stores the endpoint type and meta, and refuses to
   connect while `maint` is non-empty (the text is shown instead). A
   server-override branch can synthesize `server|localhost\nport|16999\ntype|1`.
4. `ENetClient::Init` `1401c54c4` destroys any old host, creates a one-peer,
   two-channel host with CRC32 and range coding, connects, flushes and starts a
   **10,000 ms** connect deadline.
5. The transport CONNECT does not send the application login. On the first
   application message of type **1** (hello), receive handler `1401c5c08`
   assembles the login text and sends application type **2** on channel 0.

### Observed discovery request

Every native 2.994 loopback session in the supplied fixture logs the same
byte-exact request (`GrowtopiaServer/server/logs/*/traffic.jsonl`,
`http_request.raw_hex`/`request`):

```text
POST /growtopia/server_data.php HTTP/1.0
Accept: */*
Host: growtopia1.com
Content-Type: application/x-www-form-urlencoded
Content-Length: 38

version=2%2E994&platform=0&protocol=63
```

`POST` is form-encoded, not `key|value` lines, and the period is percent-encoded.

### Observed login text

A native guest login recorded at the fixture boundary had this field order
(value bytes for machine identifiers redacted here; do not publish raw copies):

```text
requestedName|<name>
f|1
protocol|63
game_version|2.994
fz|-1
lmode|0
cbits|1024
player_age|<int>
GDPR|<int>
hash2|<redacted>
meta|<discovery meta>
fhash|<redacted>
rid|<redacted>
platformID|0
deviceVersion|0
country|<system country>
hash|<redacted>
mac|<redacted>
reconnect|1
wk|<redacted>
zf|<redacted>
```

Account mode prepends the credential fields. Decompilation of `1401c5c08`
shows the order `tankIDName|…` then `tankIDPass|…` (when
`tankid_checkbox` is nonzero), followed by `requestedName|…`. The password is
read through the secure getter `1400a4e10` for `tankid_password`, so the
plaintext password is placed in the login text. No client-side hashing of the
password is established by this evidence.

The reconstructed 2.994 login currently sends the minimal fixture-verified
subset, in this order:

```text
[tankIDName|…\ntankIDPass|…\n]requestedName|<name>
protocol|63
game_version|2.994
country|us
[player_age|<int>\n][GDPR|<int>\n][meta|<discovery meta>\n]
```

`f`, `fz`, `lmode`, `cbits`, `hash`, `hash2`, `fhash`, `rid`, `mac`, `wk` and
`zf` are machine/executable-derived values whose producers are not fully
recovered; they are deliberately not invented. The private fixture accepts the
reduced payload. Field order is preserved for the fields that are sent.

### Success, redirect and failure

- Success callback: `OnSuperMainStartAcceptLogonHrdxs47254722215a`
  (`1401adfd8` → `1402c49ac`). It compares the cached `items.dat` hash, requests
  `action|refresh_item_data` on mismatch, then loads items/media and later sends
  `action|enter_game`.
- Server transfer: `OnSendToServer` (`1401b031c`) supplies endpoint, port,
  user, token, routing/door data and an optional name. The client reinitializes
  ENet and later login adds `reconnect|1`, `user|`, `token|`, `doorID|` fields.
- Failure: `action|logon_fail` is handled at `1401c5ae4`/`1401c87c8` (the
  connection is reset); ordinary `action|log` text is displayed without ending
  the attempt. There is no recovered client-side password check.

## 2. How credentials are processed

- **Storage.** `App::SetVarSecureString` (`1400a4c10`) encodes `tankid_password`
  as byte `i` transformed by `+ i + 2 + key`, where `key` is derived from the
  machine (volume serial / serial hash). A checksum is stored in
  `tankid_password_chk` (legacy) or `tankid_password_chk2` (migrated,
  `pass_update`). A failed checksum yields an empty password, and the original
  record must not be overwritten. `client/src/save.rs` implements this
  read/decode path and never writes the source save.
- **Input limits.** The password input and secure save path use an 18-byte
  limit; the Online menu fields are capped at 18 characters. The reconstruction
  now enforces the same 18-byte bound for both GrowID name and password, and
  rejects `|`, NUL and control characters (protocol delimiters).
- **Display.** Password inputs are masked with `*` per original byte
  (`140036f5c`); the underlying text is what gets submitted.
- **Wire exposure.** The plaintext password travels in the `tankIDPass` login
  field. The ENet capture boundary shows the game protocol only; transport
  protection (if any) is not established by this evidence. Captures and logs
  in this repository mask credential fields.

## 3. How an authentication token is obtained

**2.994: there is no initial bearer token.** Authentication is the in-band
login exchange itself: the server receives `tankIDName`/`tankIDPass` (or a guest
`requestedName`) and accepts or rejects the session. The reconstruction
therefore does not need, and must not fabricate, a token for the first login.
Transfer credentials (`user`, `token`, UUID/door routing) are supplied by the
server in `OnSendToServer` and echoed on reconnection; the modern-profile code
path already implements that shape.

**5.62 contrast.** The December capture of the legacy Grow ID form shows the
first outgoing type-2 message already containing a populated `ltoken` and no
username/password fields; the game-protocol password field is empty after the
server redirect. The capture starts at the game connection, so token issuance
(fresh sign-in, resumption, expiry) happened at an HTTPS identity boundary that
was not recorded. That token is not generated by the game protocol. A follow-up
live examination of the 5.62 client recovered the boundary: the login screen is
a **WebView2 page** at `login.growtopiagame.com/player/login/dashboard`, the page
handles the Grow ID/password and returns an opaque token through the JS bridge
(`pagecontent`/`?token=`), and the client sends that token as `ltoken|`. See
[the 5.62 authentication knowledge transfer](5.62-authentication-knowledge-transfer.md).
The current Rust milestone implements a **native account panel and a loopback
synthetic identity provider** with an explicit token/confirmation lifecycle; it
does not yet embed the native WebView2 page or the production HTTPS identity
service. See the [implementation milestone](5.62-auth-implementation.md) for the
state machine, fixture contract, validation results and remaining gaps. The
`--login-file`/`--transfer-login-file` options remain explicit investigation
escape hatches, not the normal private-login path.

The `PLAYER.AUTHENTICATION` analytics event (`eventType|102_...`) reports the
outcome; it does not grant access.

## 4. What the reconstruction now implements

`client/src/network/discovery.rs` (new):

- Reproduces the observed `POST /growtopia/server_data.php HTTP/1.0` request
  byte-for-byte, with the recovered `version=<v>&platform=0&protocol=63` body.
- Parses `server`, `port`, `type`, `maint` and `meta`; refuses maintenance
  responses; validates host/port and resolves the game endpoint; forwards a
  printable `meta` value to login.
- Runs on a worker thread with 4 s connect/read/write bounds so the title UI
  cannot stall. Bounded to 64 KiB and 2.994 only (the 5.62 discovery protocol
  word was not recovered).
- Rejects short non-hostname typos with the existing IP:port guidance.

`runtime.rs` Connect path:

- A literal `IP:port` in the server field still connects directly (no behavior
  change for existing launchers and probes).
- A hostname (contains a dot, or `localhost`) or `--discover HOST[:PORT]` runs
  discovery first, then connects. An empty server field defaults to discovered
  `growtopia1.com:80`, matching the native default host (the documented hosts
  override redirects it to loopback).
- New CLI: `--discover`, `--growid NAME`, `--growid-password-file FILE`.
  Credentials come from the save in the GUI; the CLI pair exists for repeatable
  fixture validation and never prints the password.
- `player_age` and `GDPR` records are read from the save (signed i32) and
  forwarded; discovery `meta` is forwarded when printable.
- The login status keeps showing server notices during `AwaitAcceptance`; a
  rejected credential therefore displays the server's message. The probe now
  includes that message in its terminal error.

`save.rs`: added a signed (type 9) record getter for `player_age`/`GDPR`.

No gameplay, item, media, world, movement or interaction code was changed.

## 5. Validation against the private authentication server

The "private authentication server" here is the supplied GrowID fixture
(`GrowtopiaServer/server/start-growid-server.ps1`), which serves discovery over
HTTP and authenticates `tankIDName`/`tankIDPass` against an in-memory account
map. It is not an official service and stores plaintext passwords in RAM only.

Run on 2026-12-13 with an isolated instance (UDP 17491, HTTP 17492; PID 12680).
Commands and outputs are recorded in
the evidence index. Results:

| Check | Result |
| --- | --- |
| Native request reproduction | exact request/body bytes (unit test) and byte-identical loopback request observed from the Rust client |
| Discovery against the fixture | returned `server|127.0.0.1`, `port|17491`, `type|1`, `meta|localhost` |
| Maintenance response | refused with the maintenance text (unit test) |
| Fresh sign-in | guest joined TEST, `Get GrowID`, submitted the form; server created the account and sent `SetHasGrowID` |
| Credential login | new connection with `tankIDName`/`tankIDPass`; server logged `HELLO -> ACCEPTANCE_SENT GrowID=…` and `SetHasGrowID`; items validated |
| Rejection | wrong password; server logged `HELLO -> BLOCKED GrowID authentication failed`; client stayed out of the world and displayed the server notice |
| GUI Connect through discovery | Bevy smoke: discovery → login → world selector → TEST → movement → break/pickup/place → return/rejoin |
| Direct `IP:port` Connect | same smoke passed, confirming no regression |
| Rust suite | `cargo test --locked`: 215 passed, 0 failed, 11 ignored (opt-in live/private fixtures) |

The opt-in tests are
`client/src/network/login_live_tests.rs`:
`growid_discovery_returns_the_configured_game_endpoint` and
`growid_registration_then_credential_login_and_rejection`.

## 6. Remaining gaps and limits

- **Machine/executable identity fields** (`hash`, `hash2`, `fhash`, `rid`,
  `mac`, `wk`, `zf`, `fz`, `cbits`, `lmode`, `f`, `platformID`,
  `deviceVersion`) are not reproduced with native values. They were observed,
  not derived; their producers require further recovery before a real server
  parity claim.
- **`country`** is fixed to `us` in the reconstruction; the native reads the
  system locale (e.g. `gb`). Not yet wired.
- **2.994 server redirects.** `OnSendToServer` parsing and transfer login remain
  modern-profile only. The supplied 2.994 fixture never redirects, so the
  transfer field set for 2.994 is unverified.
- **5.62 token acquisition.** Native behavior examined: the login screen is
  WebView2-hosted at `login.growtopiagame.com/player/login/dashboard`, the page
  returns `status`/`message`/`token`/`url`/`accountType`/`accountAge` and the
  client uses `ltoken|`. The [implementation milestone](5.62-auth-implementation.md)
  now provides a native panel and a loopback synthetic identity provider with
  token issuance, expiry, revocation, confirmation, cancellation and logout.
  The exact native page POST schema, token-delivery precedence, refresh
  semantics and production identity contracts remain unrecovered, and the
  provider behavior is explicitly synthetic.
- **Transport security.** Only the ENet application boundary and the local
  plain-HTTP discovery request are covered. TLS/certificate behavior of the
  original HTTP component is not recovered.
- **Native save lifecycle.** The reconstruction reads saves but does not write
  them; the native automatic save timing after login/account callbacks remains
  outside this change.
- **Beta endpoint selection.** The native `beta_*` branch depends on internal
  flags whose save/UI mapping is not recovered; the Rust client uses the main
  `server`/`port` fields and ignores `beta_*`.
- **Error taxonomy.** The fixture reports credential rejection as `action|log`
  plus a blocked state rather than a terminal packet. The client surfaces the
  message and times out if no acceptance arrives. This matches the native
  handling of `action|log`; an official server's exact failure sequence is not
  established.
- **No original client was launched for this pass.** Native evidence comes from
  previously recorded loopback sessions and static analysis. The new runtime
  observations are from the Rust client against the supplied fixture.
