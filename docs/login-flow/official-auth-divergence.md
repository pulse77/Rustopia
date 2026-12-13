# Official Grow ID token flow: reference trace and verified result

**Date:** 2026-12-13  
**Scope:** username/password to opaque login token only. No UI redesign and no
claim of full native 5.62 gameplay parity.

## Result

The direct Rust HTTPS flow now works for the supplied working account:

| Account | Confirmed result |
| --- | --- |
| `account` | `server_data` → dashboard → Grow login page → CSRF validate succeeded; the identity service returned an opaque token of 472 characters. The token itself was not printed or saved. |
| `account` | After one intermittent generic dashboard response, the same flow reached Grow ID validation and returned `Your email address is not valid. Please contact support.` This matches the native client's rejection of this account. |

The successful probe used the local reference client's default client identity,
**game version 5.61 / protocol 225**. This establishes token acquisition through
that reference flow, not that every 5.62 game-login field or subsequent game
connection is compatible. No official game connection was attempted in this
milestone.

## Reference logic traced

The implementation follows these reference source paths without executing the
local reference client:

1. `client source::Authenticate` calls `Login::FetchServerData`, clears the
   HTTP cookie jar for a full login, then calls `Login::LegacyToken`.
2. `login source::FetchServerData` posts `platform`, `protocol` and
   `version` to `www.growtopia1.com/growtopia/server_data.php` with the
   UbiServices User-Agent and parses `server`, `port`, `loginurl`, `meta` and
   `#maint`.
3. `LegacyToken` generates `rid`, computes `hash = HashString("RT")` and the
   matching `klv`, then posts the dashboard fields as **`key|value\n` records**.
4. `http source::Send` retains cookies and follows up to eight HTTP
   `Location` redirects. Status 301/302/303 becomes GET; 307/308 preserves the
   method and body.
5. The final dashboard HTML supplies the element containing
   `optionChose('Grow')`; its `href` is the Grow login page.
6. The Grow page supplies the hidden `_token` CSRF field. The client posts
   `_token`, `growId` and `password` to `/player/growid/login/validate`, with
   `Origin` and `Referer`, and reads the opaque `token` from the JSON response.
7. The password is not transformed into the token. It is submitted only to the
   validate endpoint; the resulting token remains in memory.

## Confirmed implementation defects fixed

The earlier probe did not faithfully implement the reference. Its failure did
**not** establish that direct HTTPS was impossible or that WebView2 was required.

| Earlier Rust behavior | Reference behavior | Correction |
| --- | --- | --- |
| Dashboard fields joined with `&` in one form string | Pipe/newline records with a trailing newline | Reproduced `PipeBody` field shape and order |
| `HashString(mac + "RT")` | `HashString("RT")` | Corrected hash and dependent `klv` |
| Random `wk` | `wk|NONE0` | Corrected |
| Random MAC | Fixed `02:00:00:00:00:00` in `LegacyToken` | Corrected |
| Chrome User-Agent | Reference WebKit User-Agent | Corrected |
| No HTTP `Location` redirect following; only a meta-refresh check | Follow `Location`, including POST-to-GET conversion | Ported redirect handling |
| Assumed 5.62 / protocol 228 | Reference defaults 5.61 / protocol 225 | Used reference defaults for this token probe |
| Global cookie header | Domain-associated cookies retained across redirects | Added domain matching and deletion handling |

## What the observations now establish

- A fresh direct-HTTPS client **can** complete this username/password token
  flow. No persistent native WebView2 profile, browser cookie import, or token
  extraction from another process was used.
- The generic dashboard response `Please try login again.` can be intermittent:
  it occurred before one `account` attempt and disappeared on a spaced retry
  with unchanged code. It is not, by itself, an account rejection or proof of a
  missing browser feature.
- Discovery returned a `#maint` message during the successful token request.
  Its presence did not prevent token issuance in this observation.
- `accountAge:2` in a dashboard error is a response field; changing the
  submitted `player_age` did not change that response field.

## Remaining boundaries

- This is a minimal command-line probe, not a polished account UI.
- Token acquisition is verified; official ENet session establishment is not
  claimed by this milestone.
- The local reference client is secondary source evidence. The native Windows client
  remains the behavior authority for full 5.62 behavior.
- No credentials, cookies, CSRF values, or opaque tokens are logged or committed.

## Running the probe

From `title-client/`, supply the password through the environment and the Grow
ID as the argument. Successful output contains only the account, discovered
endpoint, token length, and maintenance text:

```powershell
$env:GT_OFFICIAL_PASSWORD = '<password>'
./target/debug/growtopia-rs.exe --official-login-probe '<growid>'
Remove-Item Env:GT_OFFICIAL_PASSWORD
```

Implementation: `title-client/src/network/official_login.rs`.
