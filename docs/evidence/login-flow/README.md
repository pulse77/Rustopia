# Login validation evidence (2026-12-13)

All commands ran on Windows against the supplied private GrowID fixture. Raw
session logs contain masked credentials and stay in the local, git-ignored
`GrowtopiaServer/server/logs/` tree; only redacted extracts are committed here.

## Instance

| Item | Value |
| --- | --- |
| Fixture | `GrowtopiaServer/server/login-listener-growid.exe`, PID 12680 |
| Game endpoint | UDP 127.0.0.1:17491 |
| Discovery endpoint | HTTP 127.0.0.1:17492 |
| Session | `GrowtopiaServer/server/logs/session-2026-12-13T17-29-13.748Z-pid12680` |
| Accounts | In-memory only; discarded when the fixture stops |

Started with:

```powershell
.\GrowtopiaServer\server\start-growid-server.ps1 -Port 17491 -HttpPort 17492
```

## Commands and results

```powershell
# Unit + integration suite
cd client
cargo test --locked
# => 215 passed; 0 failed; 11 ignored

# Opt-in live tests against the fixture (sequential; accounts persist in RAM)
$env:GT_GROWID_FIXTURE_PORT = '17491'
$env:GT_GROWID_DISCOVERY_PORT = '17492'
cargo test --locked growid_ -- --ignored --nocapture --test-threads=1
# => growid discovery PASS endpoint=127.0.0.1:17491 server_type=1 meta=Some("localhost")
# => growid credential login PASS name=RT...   (synthetic account)
# => growid rejection PASS message=Some("GrowID or password is incorrect. Create an account on this server first.") state=AwaitAcceptance

# Headless guest login through discovery
.\target\debug\growtopia-rs.exe --network-probe --discover 127.0.0.1:17492
# => network: await-acceptance / await-items / items-validated

# Headless GrowID login through discovery (password file is not committed)
.\target\debug\growtopia-rs.exe --network-probe --discover 127.0.0.1:17492 `
  --growid <synthetic-account> --growid-password-file <temporary-file>
# => login: server confirmed GrowID identity / items-validated

# GUI Connect through discovery, then full TEST gameplay smoke
.\target\debug\growtopia-rs.exe --smoke-test --discover 127.0.0.1:17492 `
  --assets '..\gameFiles/Growtopia v2-994' --items '..\gameFiles/Growtopia v2-994\items.dat' `
  --media-cache validation/login-smoke-media --save validation/absent-login-save.dat
# => Bevy menu Connect reached private-server world selection
# => Enter World reached loaded TEST map; movement and break/pickup/place passed

# Same GUI smoke over the direct IP:port path (regression)
.\target\debug\growtopia-rs.exe --smoke-test --server 127.0.0.1:17491 ...
# => same milestones
```

The fixture's HTTP server does not implement `world_validated`; the headless
live tests therefore join directly, matching the existing probe fallback. That
is fixture behavior, not a client exception.

## Files

| File | Contents |
| --- | --- |
| `native-discovery-requests.txt` | 13 native 2.994 `server_data.php` requests observed at the loopback fixture |
| `reconstructed-discovery-requests.txt` | the Rust client's byte-identical request (Host is the endpoint actually contacted) |
| `native-login-field-order.txt` | observed native guest login field order, machine values redacted |
| `reconstructed-login-observed.txt` | Rust login texts (fixture-masked) and server state milestones |
| `validation-20261213.json` | artifact hashes, instance details, results |

## Interpretation limits

- The fixture authenticates a GrowID against an in-memory map; it is not the
  official identity service. Official rejection bodies, rate limits, token
  issuance and persistence are not tested.
- Native evidence in this directory is from earlier recorded loopback sessions,
  not a new native launch. The only runtime executed in this pass was the Rust
  client and the supplied fixture.
- `meta|localhost` and the consent fields were forwarded as recovered values.
  Machine identifiers (`hash`, `mac`, `rid`, `wk`, `zf`, ...) were not invented
  or sent.
