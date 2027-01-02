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

4. In a new worktree, copy `mock-login.crt.pem` from the main checkout's
   `tools/private-redirect/runtime-override/out/`. Git ignores that folder. Without the certificate the
   original stops at login with "During login request error occurred: 404". The Python environment and
   server build can be used from the main checkout.
5. If another session holds the original client, ask the user; do not skip the comparison.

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
- **Physics blocks:** `scenarios/blocks.py`, 33 scenarios: ice, slime, mud, hay, snow, glue, ghost block,
  water, fans, belts, mushroom, awning, jelly, platforms, one-way blocks, slingshot, pole, antigravity.
  Two differences, fixed: the slingshot's 1.5x speed limit lasts until landing, not until the fall, and
  standing on a Ghost Block asks the server on every update (ours lost about a fifth of the requests).
- **Knockback:** `scenarios/knockback.py`, 25 scenarios: lava, cactus, saguaro, acid, toxic waste, fire,
  steam vents, bumpers, turret and spikes, from the side, above and below. No difference.
- **Doors:** `scenarios/doors.py`, 15 scenarios: door and portal travel, gates, entrances, VIP entrance,
  Evil Eye, checkpoint. One difference, fixed: after any position reset from the server our client sent
  its state at once; the original waits for its next 200 ms slot.
- **Equipment:** `scenarios/equipment.py`, 44 scenarios: double and high jump, speed items, gliders,
  slippery and grippy items, snowshoes, climbing gear, boards, floaties, slippers that run by themselves,
  boots on lava and cactus, charged jump, dash and drop jump. No difference. The replay test fails in 25
  of them if the clothing is taken off. The others get their effect from values that the server sends.
- The replay test matches all 21,224 updates of these five files. In 38 of them the speed is exactly at
  its limit and the original's own rounding decides whether one update of friction applies, so x and
  vx are not judged there. 136 more are skipped: dead, frozen, or a value was not recorded.
- **Building:** `scenarios/build.py`. Packets match. Two differences are fixed: movement packets lost to
  ENet's throttle, and the facing flag of tile change packets.
- **Locked world:** `scenarios/locked.py`, 8 scenarios in a world locked by someone else: punching a
  block, background, the lock and air, placing, wrenching a sign and the lock, cactus knockback. Packets
  match, and screenshots show the same refusal bubbles. One difference, fixed, and not about the lock:
  punching an empty tile did nothing visible in our client; the original swings, turns and reports the
  punch in its movement packet, without a tile request. The lock was placed while both were inside; the
  sound and block hit effect were not compared.
- **The other player:** `scenarios/others.py`, 14 scenarios, 2,988 frames. A puppet replays movement
  packets of the original; the Rust test `another_player_looks_as_in_563` compares position, speed,
  facing, action, face, arms and feet. Position, speed and facing matched. Fixed: the legs moved too
  fast (the original divides by 400 for other players, not by their speed limit). Fixed afterwards,
  **not compared again yet**: the sliding pose after a bumper or on ice was missing (also added for the
  own avatar, from the decompiled code only), swimming began one frame early, and the arm came back too
  fast after a punch. Known and left: our poses run on the averaged game clock, the original's on the
  plain frame time. Not covered: doors, charged punches, sounds.
- **Not tested yet:** weather that changes physics, Ice Crust, doors with a password or to another world, locked doors, respawning after death,
  camera and visuals.
- **Future work:** other frame rates (30, 120 and more). Left for a faster computer.

In a packet comparison a jump, bounce or arrival may still show up as one different movement packet:
the 200 ms slot falls on another moment of it. Compare the rest of the sequence before calling it a bug.

## Worn items: counting particles and filming

`particles/` plays the same 205 updates for every outfit and compares the live particles. Results and open
differences: [parity-handoff-2027-01-02.md](../../docs/research/parity-handoff-2027-01-02.md). Run from the
checkout root with the server and the login page of "Before a run"; about 5 s per outfit.

```powershell
$p = "tools\parity-563\particles"; $o = "client\validation\parity-563\particles"
& $py $p\outfits.py "$o\jobs.json" 11562 13428
& $py $p\count.py native $o "$o\jobs.json"
& $py $p\count.py rust $o "$o\jobs.json" client\target\release\growtopia-rs.exe
& $py $p\compare.py "$o\native.json" "$o\rust.json"
& $py $p\timeline.py $o 11562 "v2 1087"
& $py $p\film.py native "$o\film" 17247 17246 - "$o\jobs.json"
& $py $p\film.py rust "$o\film" 17247 17246 client\target\release\growtopia-rs.exe "$o\jobs.json"
& $py $p\sheet.py "$o\sheet.png" "$o\film" 0.5,1.1,1.3,2.6 11562
```

- The scripts were tidied after their last run. Only `outfits.py` and `compare.py` were tried since; start
  with one outfit.
- Create the `$o` folder first. Nothing may cover the two windows while filming.
- The original ends itself when its code is patched. `count.py` only reads memory. A run of the original must
  be allowed to finish: stopping the script leaves the client open without an owner. To end a run early, make
  its `native.json` read-only, and the script closes the client itself.
- Check the hash of `%LOCALAPPDATA%\Growtopia\save.dat` before and after a run of the original.
- Do not compile during a run of the original; it loses frames.

## Scenarios

Copy `scenarios/basic.py`. Every key must be released before the script ends. The avatar must be able
to stand still at `pos`, because a run waits for that before it starts; a start in mid-air is not
supported.
