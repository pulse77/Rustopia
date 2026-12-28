# 5.63 parity runs

Plays the same scripted inputs on the original 5.63 game and on our Rust client, each in its own
world on the private server, then reports the first game update and the first packet that differ.
Formats: [FORMAT.md](FORMAT.md).

## Before a run

1. Close Growtopia, and any Rust client started with `--control`.
2. Start the private server. `--capture-dir` is only needed to compare packets.

   ```powershell
   server\build\growtopia-server.exe --port 17246 --http-port 17247 --parity-control --no-events `
     --capture-dir client\validation\parity-563\server
   ```

3. For the original game, start the local login page. The certificate comes from
   `tools/private-redirect/runtime-override/generate-test-cert.ps1`.

   ```powershell
   $dir = "tools\private-redirect\runtime-override"
   tools\automation\.venv\Scripts\python.exe -I $dir\mock_login_page.py `
     --cert $dir\out\mock-login.crt.pem --key $dir\out\mock-login.key.pem
   ```

## Commands

```powershell
$py = "tools\automation\.venv\Scripts\python.exe"

# Record all scenarios on both clients and compare. Add names to run only some of them.
& $py tools\parity-563\parity563.py run tools\parity-563\scenarios\basic.py `
  --traffic client\validation\parity-563\server

# One scenario, one client.
& $py tools\parity-563\parity563.py run tools\parity-563\scenarios\basic.py wall --client rust

# Compare two traces, or two packet logs.
& $py tools\parity-563\parity563.py diff A.json B.json
& $py tools\parity-563\parity563.py packets A.jsonl B.jsonl

# Join the native traces for the Rust replay test.
& $py tools\parity-563\parity563.py pack client\validation\parity-563\native docs\evidence\parity-563\basic.json

# Tests. They need no game, client or server.
& $py -m unittest discover -s tools\parity-563
```

Traces, packets and `report.txt` go to `client/validation/parity-563`, which git ignores.
`--out` changes that. Packet logs can hold chat and names, so keep them out of git.

`run` returns 0 when every scenario was recorded, even if the clients differ, and 1 when a scenario
failed. `diff` and `packets` return 1 if they find a difference. All return 2 after an error.

The two clients run one after the other. The tool starts them and closes only those, also after an
error or Ctrl+C. The Rust client gets its own settings folder, because saved mod menu settings change
its physics. The tool never starts or stops the server or the login page, and it accepts only loopback
addresses. The Rust client is `client/dist/growtopia-rs.exe` unless `--rust-exe` names another build,
for example `client\target\release\growtopia-rs.exe` after `cargo build --release`.

## What each check proves

| Check | Proves | Does not prove |
|---|---|---|
| Rust replay test with a packed native trace | Our movement code gives the native result on every update, with the native frame times. **This is the exact check.** | Anything outside the recorded scenarios |
| `run` and `diff`, by update | Both clients got the same keys on the same update, and roughly the same motion | Exact equality: frame times differ between two live runs, so positions drift apart |
| `run` and `diff`, by game time | The same with part of the drift removed; one frame of difference is allowed | The same limit. Keys follow update numbers, so their times drift too |
| `packets` | Same packets in the same order, with the same type, flags, value and tile | Speeds, exact positions, the number of repeated movement packets, or timing |

A difference by update is expected in a live comparison. Look at its size, then use the replay test.

`packets` leaves out net IDs, secondary IDs, object IDs, ping replies (type 21), integrity reports
(type 25) and the unused byte after each packet. Ignored packets are counted in the output. Movement
packets go out every 200 ms at a different moment in each run, so equal ones in a row count as
one, and positions may differ by what the avatar covers in that time plus 20 px.

The private server's replies are ours. A match shows that both clients react alike to this server,
not that the live server behaves the same.

## Results so far

2026-12-28, 5.63 against this repository's server, about 17 ms per update:

- **Movement:** `scenarios/basic.py`, 10 scenarios. The replay test matches all 950 native updates
  ([basic.json](../../docs/evidence/parity-563/basic.json)). Movement packets also match.
- **Building:** `scenarios/build.py`. Tile changes match. Two differences in our client are open:
  1. In some runs, unreliable movement packets are missing, among them the `0xc20` and `0xa20` ones
     that show the arm swing to others. Reliable ones always arrive. ENet's unreliable throttle in
     our transport is a possible cause, not confirmed.
  2. Facing left, our tile change packet (type 3) has flags `0x10`. The game sends 0.
- **Not tested yet:** ice, water, springs, wind and other physics blocks, equipment, doors, knockback,
  other frame rates, how each client shows the other player, camera and visuals.

## Scenarios

Copy `scenarios/basic.py`. Every key must be released before the script ends. The avatar must be able
to stand still at `pos`, because a run waits for that before it starts; a start in mid-air is not
supported.
