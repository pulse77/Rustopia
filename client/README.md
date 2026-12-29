# Growtopia Windows client - Rust / Bevy

The primary target is live **5.62**. Windows 2.994 remains the historical
reference and private regression target. See the [current roadmap](../docs/research/next-client-milestones.md)
and [reported silent-mode connection](../docs/research/login-flow/5.62-connection-milestone.md).
Live gameplay on the current build still needs verification.

The standalone client includes menus, world loading, avatar movement,
inventory and ordinary block interactions. It uses Bevy 0.18.1 for the
window, input, rendering and audio, and reads the original RTTEX, RTFONT and
VariantDB save formats directly. It never launches or calls Growtopia.exe.

Opening the EXE directly defaults to **Live** mode with sound (`--no-audio` turns it off),
sending game version 5.63
(wire protocol 228; the recovered behavior is from 5.62). If the server answers
"update required" with a newer version, the client retries once with it and saves
the accepted version in `%LOCALAPPDATA%\GrowtopiaRewrite\game-version.txt`.
`--game-version V` overrides both.
In the Online menu, open **Server** and choose **Custom** to enter an IP and port.
After the live game server confirms sign-in, Windows Credential Manager (on Linux,
the Secret Service keyring, such as GNOME Keyring or KWallet) stores
the last Grow ID and password under `growtopia-rs/live/GrowID`. Opening Live
again fills both fields. You still press Connect to sign in. Switching to Custom
clears the fields and keeps the custom address for this run. To forget the saved
login, log out in Live or remove the entry in the system password store.
Anyone using your OS account can use the remembered login.

**Google / Apple** opens Growtopia's official login page in its own window, the
way the original client does. On Windows it needs the Microsoft Edge WebView2
Runtime, which Windows 11 includes. On Linux it needs GTK 3 and WebKitGTK 4.1
(Arch: `webkit2gtk-4.1`; Debian and Ubuntu: `libgtk-3-dev`, `libdbus-1-dev` and
`libwebkit2gtk-4.1-dev`), both to build the client and to run it. You type your details into the provider's page; this client
only receives the game token. The window's title names the site you are on.
Google may remember you in `%LOCALAPPDATA%\GrowtopiaRewrite\sign-in-browser`;
(on Linux, `~/.local/share/GrowtopiaRewrite/sign-in-browser`);
logging out in Live deletes that folder. The token itself is never saved, so you
sign in again after a restart. See
[Google sign-in](../docs/research/login-flow/google-login.md).

Explicit server and protocol arguments keep their original behavior. For the
legacy fixture, launch with `--protocol 2.994 --no-audio`. See the
[5.62 multiplayer guide](../docs/archive/5.59/5.59-packets/20261213T050929569Z-pid1240/README.md)
for a two-world fixture, controls, catalog provenance and test results.
This is captured protocol support, not complete modern-client parity. Production
asset validation remains enabled; the supplied modern catalog references assets
that are not all present locally.

The supplied game directory remains separate. No original assets, executable,
items database or saves are included in this source project.

Live gameplay uses the session's validated catalog. The modern reader supports
versions through 27. The supplied v26 file and installed v27 cache differ in
action for 381 shared IDs in the [catalog audit](../docs/research/item-coverage.md).
Use `--items FILE` to select an explicit catalog for controlled tests.
The private listener's wire adaptation remains a separate compatibility step;
the full modern catalog is retained for gameplay after correspondence checks.
See [modern item integration](../docs/archive/5.59/modern-items-integration.md).

The ordinary unequipped avatar now composes separate arms, legs, facial layers
and a silhouette shadow, with recovered idle/walk/air animation. Equipment and
special poses, such as instrument dances and sitting on chairs, remain incomplete
(see the [emote gaps](../docs/research/emotes.md#known-gaps)). Evidence and coverage are in
[`docs/research/avatar-rendering-research/README.md`](../docs/research/avatar-rendering-research/README.md).

## Server address

For a private server choose **Custom** and enter an IP and port, or pass
`--server 127.0.0.1:17091`. IPv6 uses brackets as in `[::1]:17091`.
Use `--protocol 2.994` for the legacy fixture. The recovered
`--discover HOST[:PORT]` option uses 2.994 HTTP discovery. For a custom
5.62 endpoint use `--protocol 5.62 --server IP:PORT`. Live selects its own server.

Workspace-root launchers: `scripts/run-server-only.bat` starts or reuses the private
capture server, `scripts/run-rust-only.bat` opens the packaged Rust client, and
`scripts/run-native-only.bat` opens the patched native 2.994 client (or reuses its
existing instance). Each launcher starts only its named component.

## Server traffic capture

Run `..\scripts/run-server-2.994.bat` to start or reuse the logging server and open the
patched native client. Each server run saves full incoming application packets,
queued replies, decoded fields and diagnostics in its own
`GrowtopiaServer/server/logs/session-.../` directory. Captures include login and
chat bytes and remain local. See [capture workflow](../docs/research/server-traffic-capture.md)
for starting/stopping sessions, format details and verification limits.

## GrowID registration and login

**Get GrowID** requests the connected server's registration form. Generic password
fields are masked, form submissions retain the raw input, and account settings
change only after the server's recovered confirmation callbacks. The online
menu can also send explicit GrowID credentials using the 2.994 login fields.
`--growid NAME --growid-password-file FILE` provides the same credentials to
headless probes without logging the password. The account-enabled local fixture
is documented in
[`GrowtopiaServer/server/README.md`](../GrowtopiaServer/server/README.md). Its
accounts are case-insensitive, remain in server memory until shutdown, and do
not persist world inventory. Passwords are masked in local traffic captures.
See [GrowID implementation and limits](../docs/research/growid/README.md) and the
complete [login and authentication flow](../docs/research/login-flow/README.md) for
discovery, credential processing, token boundaries and fixture validation.

## 5.62 account authentication (private synthetic provider)

In this private fixture, account mode sends
the Grow ID and password only to a **loopback** authentication provider and
sends only the issued `ltoken` to the game server. Use:

```powershell
.\target\debug\growtopia-rs.exe --protocol 5.62 --server 127.0.0.1:17491 `
  --auth-server http://127.0.0.1:17492/mock-auth --auth-mode account `
  --assets $env:LOCALAPPDATA\Growtopia --items "$env:LOCALAPPDATA\Growtopia\cache\items.dat"
```

Enable **Sign in with Grow ID**, enter a synthetic fixture account
(`test1`/`testpass` or `test2`/`testpass`), and press Connect. The client shows
authentication progress, rejection/retry, `Signed in as ...`, **Log out**, and
requires an explicit game-server `SetHasGrowID` identity confirmation before it
reports `Authenticated`. Every new game connection, including a retained-token
reconnect or redirect, must confirm the identity again. World selection and
Enter World are blocked until that confirmation. Guest mode remains separate
and never claims an account. Expired/revoked sessions return to the login
panel; they do not fall back to guest. The authenticated pause menu exposes a
Logout entry, and Escape/close/Cancel all cancel an in-flight login.

The auth provider and game endpoint must be loopback/private. The fixture is
built with `scripts/modern559-build-fixture.ps1 -Auth` and run with
`scripts/modern559-run-fixture.ps1`; see
[the implementation milestone](../docs/research/login-flow/5.62-auth-implementation.md).
This does not reproduce the native WebView2 page, production HTTPS identity
service, captcha, or Google/Apple/Ubisoft identity providers.

`--auth-smoke`, `--auth-cancel-smoke`, `--auth-dismiss-smoke` and
`--auth-confirm-smoke` are automated window checks for account entry, world
entry, logout, account switching, reconnection, cancellation, and
unconfirmed/mismatched identity rejection. They use only the synthetic fixture
accounts.

The cancel and dismiss checks need a sign-in page that takes its time. Send
`delay_ms=5000` to the test server's `/mock-auth/control` first. The window must
have the keyboard focus. `--smoke-test` plays through the menus; with
`--server` it also walks, breaks, picks up and places in the world TEST, which
needs a server started with `--flat-worlds`.

## Dialogs

Enter presses the confirm button (OK, Yes) of a dialog or message, also while typing in one of
its fields. Escape cancels. On the login page Enter presses Connect.

## Chat

In a world, press Enter or click the chat bubble to open chat. Type a message
and press Enter to send. The input sits at the bottom of the console, above
its drag handle. Press `/` to start a command directly; `/help`
shows the private server's supported commands. Escape closes the draft without
sending. Typing suppresses movement and tile editing. Messages and command
responses appear in the console, with no speculative local echo.

Commands are handled by the connected server. Drafts allow up to 256 UTF-8
bytes; protocol delimiters and control characters are excluded. The editor is
append/backspace only. See [chat evidence](../docs/research/chat-implementation.md)
and [server-driven speech bubbles](../docs/research/chat-bubbles/README.md).
Incoming console messages and displayed history now retain up to 512 lines,
including the observed 94-result search burst; this is a rewrite resource limit.
Console scrolling remains pending native UI verification.

## Inventory and ordinary block interactions

Consumables (metadata action8) now use the recovered shared2.994 path: select
an item and click a nearby tile. Empty/occupied targets can send attempts;
the server decides success and consumption. Spray use emits a puff without
the ordinary placement hand pose; Water Bucket emits splash droplets/audio.
The333ms repeat gate is shared across consumable selections. The private
fixture's instant fertilizer rule is still a server shortcut. See
[consumable recovery and native verification](../docs/research/consumables/README.md)
for coverage and unsupported effects.

The world HUD uses the original framed inventory grid, four-slot quickbar,
yellow selection corners, action column and right-hand hamburger icon. Click
the inventory/console handles briefly to fold them, or hold and drag vertically
to show more or less of each panel. Click the hamburger icon or press
Escape for Exit World, Respawn, Options, Get GrowID and Back. Options returns to
the world without disconnecting. A bounded server-driven generic-dialog flow is
now implemented; social behavior and other dialog records remain pending.
See [HUD coverage](../docs/research/world-hud.md).

After joining a private world, click a confirmed inventory slot to select it.
Hold the left mouse button over a nearby tile to punch with Fist (18), or place
an ordinary block from the selected stack. Walk over a dropped item to request
pickup. The world and quantities change on server replies. Inventory paging,
quantities and item icons use the loaded catalog and original textures.

World locks gate breaking, placement, planting and pickup using user IDs and
the controlling lock's owner/access list. Parent locks take precedence over
the world lock. Public doors permit passage without granting building access.
Only a lock's owner can remove it or change its permissions. The private server
also enforces these checks against other clients and forged packets.
Use `/give 242 1`, place the World Lock, then wrench it to grant access by user ID
or enable public building. This fixture uses temporary guest identities and
in-memory worlds; see [permission coverage](../docs/research/world-permissions/README.md).

Dirt surfaces now use the original grass-topped connected frames, with edges
and corners selected from neighboring tiles. Covered dirt joins into the dirt
mass; inventory and dropped dirt use the grass-topped representative frame.
Horizontal, vertical, outer-edge and cave connection modes are also supported.
See [tile connection recovery](../docs/research/tile-connections.md) for evidence and limits.

The base punch interval and ordinary reach come from Windows static evidence.
Ordinary blocks now show the original four-frame damage cracks from subtype8
updates and recover after their catalog reset time. The private server uses
catalog durability with a fixture fist increment6: Dirt3 hits, Rock10 and
Crystal15. Pickaxe damage bonuses remain unverified and are not implemented.
Ordinary planted trees now decode their age/fruit data, grow using whole-second
timing, and render the original tree layers and mature fruit. Seed placement
requests and confirmed planting/tree-update/removal responses are supported.
Seed-on-tree splicing requests and authoritative replacement/inventory updates
are supported in both protocol profiles; recipes require a capable server.
See [splicing coverage](../docs/research/seed-splicing/README.md). Grow sprays now have a
simple private-server rule: consume one spray to instantly mature a growing tree.
Use `/give 228 5`, select Grow Spray Fertilizer, and click a nearby growing tree.
The normal launcher uses the fertilizer listener on 17360 (media 17361); relaunch
an already open client to use it. Earlier listeners retain their in-memory state.
See [fertilizer shortcut](../docs/research/fertilizer-shortcut.md) for supported sprays and
validation. Native fertilizer behavior, tree damage
and the complete native harvest loop remain pending; see
[seed growth recovery](../docs/research/seed-growth-research/README.md).
The private seed fixture now supports a tested planting/growth/harvest loop;
open `run-seed-test.cmd`, join TEST and use `/give 3 5` to obtain Dirt Seeds.
See [private seed server](../docs/research/seed-growth-research/private-server.md).
The current gameplay launcher includes 748 unambiguous wiki-recipe seed
pairings in either order. For Grass, use `/give 3 1` and
`/give 11 1`; plant one and apply the other before the first tree matures.
The33 unresolved/conditional source rows are reported separately. Earlier
listeners are preserved with their separate in-memory state. See
[recipe import](../docs/research/splicing-recipes/README.md) and
[splicing setup and validation](../docs/research/seed-splicing/README.md).
Seed inventory/quickbar icons use the original two-layer seed atlas and green
slots. Nearby placement cells show the original tile grid; walking over a tree
shows its name and harvest countdown. See [seed UI](../docs/research/seed-growth-research/seed-ui.md).
With Wrench selected, use the [nameplate markers](../docs/research/player-wrench.md)
for self and remote player requests. Tile requests remain separate. See
[World Lock permissions](../docs/research/world-permissions/README.md) and
[inventory dialogs](../docs/research/inventory-dialog-completion/README.md)
for fixture coverage. Select clothing and activate it again to request a change.
A [dialog item picker](../docs/research/vending-inventory-activation.md) uses
the backpack grid. Its submission format still needs a matched live check.

Ordinary [punch and build effects](../docs/research/punch-effects-implementation.md)
are implemented. Specialized effects, equipment rules and exact inventory
geometry remain open.
See [interaction milestone](../docs/research/interaction-milestone.md) and
[Windows recovery](../docs/research/interaction-research/README.md).
See [progressive breaking](../docs/research/block-breaking-implementation.md) for the
recovered behavior, server patch and validation.

From this directory, verify the isolated server loop:

```powershell
cargo test --locked
cargo build --locked
.\scripts\world-smoke.ps1 -InteractionProbe
.\scripts\network-smoke.ps1 -WindowSmoke
```

`--interaction-probe TEST` changes tiles and inventory and requires a fresh
isolated supplied-server fixture; the script copies the server executable and
keeps its logs, media cache and captures under `validation/`.

## Server Dialogs

The client handles the recovered ordinary label/icon/text/input records from
`OnDialogRequest`, displays a modal using original fonts/artwork, and sends
the server-provided dialog name, embedded data and named input fields on OK.
Ordinary Cancel and the cross close without submitting. Unsupported records
are reported rather than submitted as incomplete forms. Item quantities and
world objects remain authoritative server state.

The supplied server ignores Drop/Trash/Info by default. An opt-in, separate
disposable dialog fixture now exercises authoritative Drop objects/inventory,
two-stage Trash, cancellation, Info, invalid quantities, stale returns and lock
permissions. Its wording and confirmation policy are test-authored. Spacers and
named custom submit buttons are supported; URL/special buttons remain unsupported.
See [inventory dialog completion](../docs/research/inventory-dialog-completion/README.md)
and [earlier dialog recovery](../docs/research/dialog-research/README.md).

## Admin menu (mod menu)

F1 opens a developer/admin panel (cargo feature `mod-menu`, on by default; build
with `--no-default-features` to leave it out). Its source is `src/mod_menu/`; the
game only exposes neutral hooks (`avatar::controls`, `network::diagnostics`,
`Players::camera_focus`) whose defaults are the recovered native values, so the
native replay tests run unchanged with the menu idle.

- **Window:** drag the title bar to move the menu, and a side, the bottom or a bottom
  corner to resize it. The `-` button or a double click on the title folds it. A wide
  menu shows its sections in two or three columns, a narrow one wraps its tabs. The
  scroll bar can be dragged. Place and size are remembered.
- **Move:** fly (arrows/WASD, S or Down descends), noclip, extra or infinite air
  jumps, surface overrides, freecam, teleport (Shift+click), the pathfinder
  (Ctrl+click) and per-world waypoints. Fly routes jump from block to block. Walk routes
  use only what the avatar can do itself: every move is tried out with the game's own
  physics first, then played back exactly. They follow the switches that are on, such as
  god mode or extra jumps, and end as close as possible if there is no way.
  - **Grab drops from afar:** hold G over a drop and click. The avatar flies there, picks up
    everything in that tile and flies back, all sent at once. The border shows what a click
    would do: green comes back, orange has no way back and stays there, red does not work,
    white is still planning. Scripts use `player.grab(x, y)`.
  - **Ignore portals:** walking into a portal does nothing. Click it with the fist, right-click it
    or press Up to use it, like a door. The pathfinder then goes through portals.
  - **Door-hopper:** hold H over a door or an empty tile and click. The client joins the world it
    is in as `WORLD|ID`, and the server moves the avatar to that door without a reload. An empty tile gets a Door, or a
    Screen Door, first. A door without an ID gets a random one, about 2 seconds after
    it was placed or changed, and keeps its label and destination. The border shows what a click would do: green hops, blue places a door
    first, red does not work. IDs are remembered per world, so those doors work from any
    distance. Scripts use `player.hop(x, y)`.
  - **Follow** next to a player repeats each of their movement packets as our own (position,
    speed, facing, ground, jump) in the network poll that received it. **Head walk** does the
    same one block higher, and at their real height while a block is in the way there. The
    pathfinder brings the avatar near first and after a door or respawn.
  - Punches, builds, chat, hurts and deaths are not copied. Contact with tiles is not
    checked while copying. A movement key or Cancel route stops it, and so does a server
    that moves the avatar back three times in a row.
- **Combat:** god mode ignores only the client's own contact deaths; server kills
  (OnKilled, freeze state 2) still apply. Anti-knockback can still report hurt to
  the server. Anti-bounce covers bumpers and springs/launchers separately.
- **Physics:** sliders for every movement constant, the movement packet gap,
  punch range (fist) and build range (placing, wrench, other items) in blocks
  beyond the hitbox (native 2 each), and an extra dropped-item pickup margin.
- **Vision:** grid, collision, hazard and edit-rights overlays, hitboxes, tile
  inspector, item/player info, layer and weather hiding, minimap and tile search.
- **Auto:** auto-harvest, auto-farm over an Alt+dragged area, and a recorder that
  stores game actions (movement input, edits, activations, chat), not mouse clicks.
  Auto-farm breaks, places or plants, or runs the **full cycle** by itself: harvest ready
  trees, collect the drops, place the blocks and break them, collect again, replant, wait.
  - The crop is a block and its seed: the item selected at the start, or the one set with
    **Farm selected item**. Only ordinary foreground blocks can be farmed.
  - Every free tile above solid ground in the area is used for blocks first, then for a
    tree. It breaks only blocks it placed itself, and leaves other blocks and trees alone.
  - It walks, punches and builds with the ordinary reach and delays, and never drops,
    trashes or trades anything. **Seeds to keep back** are planted only when nothing is
    left growing. Auto-harvest is ignored while the full cycle is on.
  - Pressing a movement key pauses it until 3 seconds after the last one. It also waits
    while a window is open, after a death, while your own route or playback runs, and when
    the bag is full. Leaving the world clears the area, which stops it.
  - A tile the server keeps refusing, or a tile or drop it can't reach, is left alone for a
    minute. The menu shows what it is doing or waiting for, and the totals.
- **Network/Debug:** packet viewer with credential redaction, raw packets, fake
  incoming packets, simulated latency/jitter/loss, server-correction (desync)
  view, pause/step/time scale and native trace replay.

Everything here applies immediately, on private servers and on live servers alike. Settings are saved to `%LOCALAPPDATA%\GrowtopiaRewrite\mods.json`.

## Lua scripts

The Lua tab of the F1 menu runs Luau scripts from
`%LOCALAPPDATA%\GrowtopiaRewrite\scripts`. Scripts work on private and live servers
alike, and the tab has a code editor. See [LUA.md](LUA.md) for the editor, the API, the examples, the limits and the gaps.

The cargo feature `lua` is on by default and builds the Luau VM from source, so it needs a
C++ compiler. The iPhone build leaves it out.

## Run the built client

`dist/growtopia-rs.exe` is the built executable. Its window title is
`Growtopia: Rust`. Run it from this workspace, or
place a copy alongside the original `interface`, `game`, and `audio` directories.
The executable searches its own directory first, so the working directory is
irrelevant when it is deployed with the assets. Keep a backup of the original
executable if you manually replace it.

`package.ps1` builds the optimized release profile for normal play. The CPU
renderer now avoids the covered menu background, reuses sampling work and visits
only visible tiles. See [performance measurements and remaining work](../docs/research/performance.md).

```powershell
.\dist\growtopia-rs.exe
.\dist\growtopia-rs.exe --assets '..\gameFiles/Growtopia v2-994'
.\dist\growtopia-rs.exe --save '..\GrowtopiaServer\GrowtopiaGame\save.dat'
```

### Saved settings and cache

This client keeps its own files in `%LOCALAPPDATA%\GrowtopiaRewrite` on Windows,
`~/.local/share/GrowtopiaRewrite` on Linux (or under `$XDG_DATA_HOME`) and
`Library/Application Support/GrowtopiaRewrite` on iPhone. It never writes to the
original game's folder.

| Path | Contents |
| --- | --- |
| `save.dat` | Settings, in the original VariantDB format |
| `cache/` | Downloaded media and `catalog/<fingerprint>.dat` item databases |

- **First launch.** On Windows, if there is no save of our own, settings are
  copied once from `%LOCALAPPDATA%\Growtopia\save.dat`. Later changes in either
  client do not reach the other.
- **Saving.** Settings are stored about a second after the last change, and on
  exit. Each write goes to a temporary file that then replaces the save in one
  step. If several clients run at once, the last one to change a setting wins.
- **Passwords.** Our save never holds the Grow ID password, its checksums or the
  Personal Settings password. The live login stays in Windows Credential
  Manager or the Linux keyring. The 2.994 password must be typed each session, and a Personal
  Settings password locks that page only until the client closes. The Personal
  Settings choices themselves are kept. All other records, including unknown
  ones, are preserved.
- **Damaged save.** It is renamed to `save.dat.unreadable-<time>` and the client
  starts as if on a first launch.
- **Item databases.** The three most recently used copies are kept, always
  including the current one, so live and private servers do not replace each
  other's.
- **Older builds** used `media/` instead of `cache/`. It is renamed on launch. If
  both exist, missing files are moved into `cache/` and differing old versions
  stay in `media/`. If the folder is in use, the client keeps using `media/` and
  tries again on the next launch.

`--save FILE` reads that file instead and never changes it, because it may be an
original or fixture save; changes then last for the session. The one exception is
the default path of our own save, spelled in full. On iPhone the app itself
supplies the paths, so they are treated as ours. A missing file uses defaults; a
corrupt or unsupported one produces an error. Loaded credentials are masked and
never logged. Machine-bound password checksums are validated using the native
rules.

`--write-save NEW_PATH` additionally exports the session's settings to a **new**
file on exit. Existing output files are refused. Combined with `--save FILE`, the
export preserves that file's untouched credential bytes, checksums and unknown
records. It is the only output that can contain a password.

## Automated control (MCP)

`growtopia-rs --control` opens a local control channel: a random 127.0.0.1 port and token,
written to `%LOCALAPPDATA%\GrowtopiaRewrite\control.json`. `growtopia-rs mcp` is a Model
Context Protocol server on stdio that drives that client. The workspace `.mcp.json` registers
it for Claude Code as `growtopia-rs` (build with `cargo build` first).

Tools: `launch`, `status`, `connect`, `join_world`, `leave_world`, `move`, `jump`, `stop`,
`select_item`, `use_tile`, `activate_tile`, `read_tile`, `inventory`, `console`, `chat`,
`screenshot` and `quit`. They use the same calls as the menus and keys, and movement works
while the window is in the background. `connect` uses only the login saved in Windows
Credential Manager and never types a password. On the live server, `chat` and placing items
act on the real account.

`--check-live-menu [--world NAME [--stay SECONDS] [--screenshot NEW.png]]` drives the
visible Live menu: Play Online, then Connect with the saved login. With `--world` it also
enters that world, waits `--stay` seconds (default 3), saves a window screenshot to a new
file and exits. Use it to check live gameplay without driving the window by hand.

`--capture`, smoke tests, probes, benchmarks and `--check-live-menu` never write a
save and do not store the first-launch import.

Privacy consent currently changes only in memory, matching the recovered
callback; its broader original persistence path remains unverified.

## Title screen

Set `const CUSTOM_SCREEN: bool` near the top of `src/render.rs` and rebuild
with `cargo build --release --bin growtopia-rs` from `client/`. Run the new
executable in `target/release/` or copy it to `dist/`.

- `true` (default) shows the adjusted Rustopia logo and `1.0`. The client looks
  for `assets/rustopia_logo_gemini1.jpeg` beside the executable first, then in
  `assets/` inside the game asset directory (on iPhone,
  `GrowtopiaAssets/assets/`), then in the build workspace under
  `gameFiles/assets/`. If absent, the original logo
  appears with the custom version label.
- `false` skips custom asset loading and restores the original logo, its
  717 x 302 layout and the `V2.994` label.

The custom title draws copper-trimmed buttons with hover feedback in code.
The complete scenery set also enables the gradient sky and sun glow.

With the switch enabled, place `hills1.png`, `hills2.png`, `hills3.png`,
`sun.png` and `clouds.png` alongside the custom logo. Each file uses the same
search order as the logo. The PNG hills run from far to near. If any layer
is missing, the title falls back to the complete animated RTTEX scenery.
The switch leaves gameplay scenery and network version negotiation unchanged.

## Build and verify

Run repeatable performance checks (no original client, server or save is opened):

```powershell
.\scripts\benchmark.ps1
.\scripts\benchmark.ps1 -Window -Sizes 1024x768,1536x1152
```

The first command builds release and measures CPU composition for title/login,
ordinary synthetic worlds at two zoom levels, movement and full-frame copying.
Each case has 10 warmups and 120 measured samples; CSVs include mean, p50, p95,
p99 and a deterministic pixel hash. Asset/item loading and PNG encoding are
excluded. The window mode instead runs the same world through a real Bevy
window and image upload, with 60 warmup frames and 120 measured frames. It
reports update cadence, CPU composition and CPU image-update duration; these
are not GPU timestamps or confirmed presentation FPS. Default VSync is retained.
Results and machine/item/executable metadata go under `validation/performance/`.
Use `-Profile debug`, `-Samples N` or `-SkipBuild` for comparisons. Both modes
use synthetic guest/player state and refuse to overwrite an existing CSV.

Use Rust's Windows MSVC toolchain and Visual Studio C++ Build Tools.

```powershell
cargo build --locked
cargo test --locked
.\target\debug\growtopia-rs.exe --smoke-test
.\target\debug\growtopia-rs.exe --smoke-audio
```

`--smoke-test` runs a real Bevy window, captures the GPU frame to
`validation/bevy-window.png`, exercises a keyboard text event and menu/settings
actions, and exits. `--smoke-audio` additionally loads the original theme and
requires a live Bevy audio sink. These are scripted integration checks; they do
not substitute for manual native mouse/input acceptance.

For reproducible image comparison, render the same composer without opening a
window:

```powershell
.\target\debug\growtopia-rs.exe --capture validation/title.png --size 1536x1152
.\target\debug\growtopia-rs.exe --screen online --capture validation/online.png --size 1536x1152
.\target\debug\growtopia-rs.exe --screen options --capture validation/options.png --size 1536x1152
```

## Install on an iPhone

`tools/ios/install-ios.ps1` automates the whole step after a push: it waits for
the `iPhone IPA` GitHub workflow, downloads the unsigned IPA, signs it with your
Apple ID and installs it over USB. Setup and options are in
[`tools/ios/README.md`](../tools/ios/README.md).

## Implemented scope

- Title logo, sun, three hill layers, 20 depth-sorted drifting clouds, four menu
  buttons, version label, entry motion and logo bob.
- Play Online form with saved name/GrowID/password, GrowID checkbox, disabled
  credential fields, masking, input limits, Tab, Ctrl+A, Backspace/Delete.
- Options sliders, scrolling, profile ID, touch/Enter/zoom preference checkboxes.
- Original About credits and links with Cancel/Launch confirmation.
- Local Personal Settings password gate, confirmation and preference flags;
  Privacy explanation and marketing checkbox.
- Local/remote avatar lifecycle, original base character artwork, ordinary walking/jumping,
  solid and directional tile collision, movement packets, position corrections and camera/zoom.
  Use A/D or arrows to move, W/Up/Space to jump and the wheel to zoom.
  Local physics subdivides slow rendering frames into updates no longer than
  1/60 second to prevent predictive wall checks from trapping the avatar short
  of a block. This timing policy and native collision evidence are recorded in
  [collision cleanup](../docs/research/collision-cleanup.md).
  See [avatar coverage](../docs/research/avatar-implementation.md) for timing and rendering limits.

Run the reconstruction-only private-fixture movement check from this directory:

```powershell
.\scripts\world-smoke.ps1 -MovementProbe
```

The new `--movement-probe TEST` option also accepts the existing `--server`, `--assets`,
`--items`, `--media-cache` and `--world-capture` options. It waits for OnSpawn and checks
scripted walking, jump height and landing while sending state packets.
- Original OGG theme and WAV click audio, volume control, resizing, and Quit.

The selector, avatar, inventory UI and block interactions are implemented.
Remaining title and menu gaps include cloud RNG/velocity/easing, full text-editing behavior, scrolling inertia,
startup splash screens and some account-dependent menu branches.
The current renderer composes a CPU RGBA canvas and presents it through Bevy;
it does not reconstruct Proton's original OpenGL component architecture.

Static evidence and verification are recorded in `../docs/research/title-reconstruction.md`.
The source is MIT licensed; dependency license metadata is in
`DEPENDENCIES.md`. Original game assets retain their original ownership/licensing.

## Private-server login, item/media validation and world-select response

The packaged `dist/growtopia-rs.exe` includes the current gameplay reconstruction.
Launch with an explicit IP endpoint, select Play
Online, disable GrowID, enter an ASCII guest name and press Connect:

```powershell
.\target\debug\growtopia-rs.exe --server 127.0.0.1:17091
.\target\debug\growtopia-rs.exe --network-probe --server 127.0.0.1:17091
```

The probe needs no assets or save and exits zero only after item validation.
It exits nonzero on rejection, disconnect, hash mismatch, malformed supported
packets or timeout. It sends a fixed synthetic guest name and logs local state
labels plus item version/count/hash/source. It never reads account credentials.
After acceptance, a matching cache is parsed; absent/stale caches cause
`refresh_item_data`, followed by validation of the subtype-16 response.
Downloaded records remain in memory and no supplied database is overwritten.
The item-only probe stops there. GUI Connect continues through the media gate,
updates missing/mismatched files in a separate cache, sends `enter_game` and
opens the world-selection screen. Editing a name sends type-3 `validate_world`
after two seconds; the `world_validated` reply selects the Enter/Create prompt.
Return or Enter World sends type-3 `join_request`; validation does not gate joining.
The initial map uses original textures and checked Windows world/tile readers.
Unknown tile-extra types fail explicitly. Back in the map requests the selector;
Back in the selector disconnects and returns to login. Recovered 2.994 HTTP
endpoint discovery is implemented for hostnames, an empty field or
`--discover`. For modern connection retries see [live connection chat](../docs/research/login-flow/login-chat.md). The
minimal guest login omits native device identifiers and uses a deterministic
NUL trailer; full native login parity remains unverified. Cancel or Escape
closes the connection.

The server needs HTTP asset serving for mismatched media. From the workspace
root, use `--gameDir` to select the modern database and its matching asset folder:

```powershell
.\GrowtopiaServer\server\run.cmd --http-port 17092 --gameDir "gameFiles/Growtopia v2-994"
```

The server converts modern `items.dat` to backward-compatible network version 3
in memory and serves assets from the same folder. Supplied files are unchanged;
explicit `--items`/`--assets` override these defaults. A conversion-only check
passed for this folder (version 26 -> 3, 16,434 records, 5,560 texture omissions).

The multiplayer fixture now exchanges remote players, movement and departures;
clients in TEST share chat, block edits and dropped objects. The server changes
are retained as `server/patches/multiplayer.patch`; apply them with
`scripts/apply-multiplayer-server.ps1` and rebuild the server when using a fresh
copy of the supplied server. See [live multiplayer](../docs/research/multiplayer-milestone.md).
Run `scripts/multiplayer-smoke.ps1` for focused gameplay validation with three
live connections and no menu UI checks. `-ServerExecutable` reuses a compiled
server by copying it into the isolated smoke directory.
The smaller preconverted database remains a repeatable test fixture, rather than
the recommended normal launch configuration.

In a second console at the workspace root, run the client:

```powershell
.\client\target\debug\growtopia-rs.exe --server 127.0.0.1:17091 --assets "gameFiles/Growtopia v2-994"
```

Download targets are confined to `%LOCALAPPDATA%/GrowtopiaRewrite/cache` by
default. `--media-cache DIR` selects another overlay outside the supplied assets.
Each download's raw-file hash is checked before publication; RTPACK data is not
inflated for hashing. The original asset directory is read-only.

From `client`, run the longer headless check:

```powershell
.\target\debug\growtopia-rs.exe --world-select-probe --server 127.0.0.1:17091 --assets '..\gameFiles/Growtopia v2-994' --media-cache validation/manual-media-cache
.\target\debug\growtopia-rs.exe --world-load-probe TEST --server 127.0.0.1:17091 --assets '..\gameFiles/Growtopia v2-994' --world-capture validation/new-world.png
```

Use `--items FILE` for an explicit read-only network/cache database. The GUI
otherwise considers `items.dat` in the asset directory if present. A differing
hash causes refresh before parsing that candidate. The headless probe defaults
to no cache. The standalone item checker supports database versions 1–27
without a protocol flag. Version 27 adds a little-endian 16-bit length and
that many opaque bytes after each record's version-26 suffix. A local
version-27 catalog can be used with either profile when it matches the
server's catalog. Receiving version 27 on the wire requires the 5.62 profile
(`--protocol 5.62`). The supplied 2.994 server fixture reads catalog files
through version 26.
Inspect a file without networking:

```powershell
.\target\debug\growtopia-rs.exe --check-items '..\gameFiles\items-5.59.dat'
.\target\debug\growtopia-rs.exe --network-probe --server 127.0.0.1:17091 --items '..\GrowtopiaServer\GrowtopiaGame\items-legacy-avatar.dat'
```

With the supplied local fixture available, validate against an isolated server
copy (both CRC and range coding enabled):

```powershell
cargo build --locked
.\scripts\network-smoke.ps1
.\scripts\network-smoke.ps1 -WindowSmoke
.\scripts\world-smoke.ps1
.\scripts\world-smoke.ps1 -ValidationFixture
```

The script uses separate loopback UDP/HTTP ports, copies the server executable
to a new validation directory, tests item paths, five required media downloads,
warm cache reuse and the world-select response, and stops only the server it
created. `-WindowSmoke` exercises menu Connect, world selection, TEST map loading
and return to the selector in a real Bevy window. `world-smoke` parses/captures
the supplied fixture's 100x60 map. The supplied listener ignores validation;
`-ValidationFixture` compiles a separate copied fixture with the recovered reply
shape, leaving supplied source/data untouched. The headless probe waits up to
two seconds for validation before joining; this fallback is a probe policy.
The GUI follows the recovered single in-flight request behavior without that timeout.
The legacy fixture's serialized format agrees
with the Windows 2.994 network reader; its converted item values are not an
authentic 2.994 database. Original-client runtime comparison remains pending.
See `../docs/research/media-gate-milestone.md` and `../docs/research/media-recovery.md` for current
coverage. The item/handshake milestone reports record the earlier slices.
World coverage and limits are in `../docs/research/world-loading-milestone.md`; static
contracts and provenance are in `../docs/research/world-selection-research.md` and
`../docs/research/world-loading-research.md`. Initial tile rendering, camera and selector
floater placement remain approximate. No original runtime parity is claimed.

## Door Collisions

Air Vents and ordinary access doors now obey unowned/public/owner/access-list
permissions using userID, including parent and world locks. VIP Entrances use
their own permissions. Native denied and owner collision endpoints match the
reconstruction. Run `scripts/validate-doors.ps1` after building the copied door
fixture with `scripts/build-door-fixture.ps1`. See
[door evidence and special-door limitations](../docs/research/door-collision-research/README.md).

Door wrench dialogs now support a Public checkbox, Save and Cancel. Confirmed
single-tile updates change access collision immediately; checkbox edits alone
do not alter permissions. The copied door fixture supplies this workflow and
refuses unauthorized edits. See [wrench evidence and validation limits](../docs/research/door-wrench-research/README.md).

Selecting Wrench also marks nearby wrenchable foreground items using the
original pulsing overlay artwork. Eligibility uses item flags, not lock access
or collision type. See [marker rules and evidence](../docs/research/wrench-marker-research/README.md).

## Lava and death

Ordinary punch/build hand animation and particles are implemented using the original `player_puncharm.rttex` and `particles.rttex`. Hand feedback starts on local interaction; successful server damage/break replies produce hit puffs. Building emits smaller puffs while the hand reaches toward the target. Remote hand actions are supported. See [implementation and remaining parity gaps](../docs/research/punch-effects-implementation.md).

Chat emotes (`/dance`, `/love`, `/fp` and the rest), smileys in speech, blinking and their particles follow the recorded native client. See [emotes](../docs/research/emotes.md) for coverage and gaps.

Seeds use a separate native animation: the seed sprite flies from the avatar toward the planting spot, then shrinks and fades. Local and remote planting carry the seed item ID in movement packets; planting skips the ordinary extended hand and build puffs. See [the Windows trace and timing limits](../docs/research/seed-placement-animation/README.md).

Dropped blocks and seeds now bob and grow into view using the original pickup artwork, shadows and quantity placement. Pickup presentation respects the recovered spawn/retry timing. Selecting an inventory item shows its name and rarity above the clicked slot, fading in for300ms and disappearing after2.5 seconds. See [dropped-item evidence](../docs/research/dropped-item-animation/README.md) and [selection-label evidence](../docs/research/item-selection-popup/README.md).

The client now handles lava burn feedback/knockback, deadly tile contact, and server death/respawn callbacks. Run `scripts/start-hazard-server.ps1` (seed-patched fixture required), then `run-hazard-test.cmd` to connect on UDP17330. Join TEST; `/give 4 5` grants lava and `/give 162 5` grants Death Spikes. Select, place and walk into them. Menu Respawn is also supported.

The incremental fixture source is preserved in `server/patches/hazards.patch`. A fresh isolated TEST can be checked with `--hazard-probe TEST`. See `../docs/research/hazards-research/README.md` for static provenance, verification and remaining gaps. Lava hurts and bounces; the recovered client has no local lava health counter. The one-second fixture respawn delay is explicit test policy.

## Drawing

The game draws on the GPU and falls back to drawing on the CPU when there is no
usable one. `--cpu-render` forces the CPU, for comparing the two or if a graphics
driver draws wrongly. The first line of output says which is in use.

## iPhone

The unsigned iPhone workflow builds when it is started by hand (`tools/ios/install-ios.ps1 -DispatchBranch main`) or on a push to `ci/ios-ipa`. It requires the macOS runner and Apple SDK. Signing and installation are separate. Keep the same bundle identifier and app container to retain imported files. The IPA contains no game assets. Import your own files into Files > On My iPhone > Growtopia Rewrite > GrowtopiaAssets and reopen the app.

The iPhone build uses the interactive 5.62 path with audio disabled. Tap a field to open the keyboard. Return advances from account name to password, enters the typed world or sends chat. Done dismisses editing without submitting. The Windows credential store is unavailable on iOS.

**Google / Apple** in the Live login opens the provider's page in an iOS sign-in sheet. The client catches the returned address and finishes on Growtopia's login host. Google sign-in has worked on a real iPhone; Apple is untested. The game token stays in memory, so you sign in again after closing the app. See [iPhone sign-in](../docs/research/login-flow/ios-return.md).

Tap **Info** at the top right of the title to toggle viewport diagnostics. The overlay stays enabled across pages until toggled again or the app closes. It shows physical pixels, logical window points, scale, canvas size, visible sprite size in points, safe insets in left/top/right/bottom order and keyboard top in points. It contains no account or chat data.

The main and import windows use the primary screen in borderless mode. The game reads safe insets and the docked keyboard layout guide from its UIKit view. It fits the canvas to the safe area and pans only the visible portion when a focused field would be covered. Touch positions use the same crop. Pinching with two free fingers in gameplay changes the world camera independently of this layout.

Gameplay uses the original arrow, jump and punch artwork from your own game files, with the original layout and touch rules. Options has **Enable touch controls** and **Add jump button to the left too**. Drag to scroll Options and dialogs. See [touch-controls.md](../docs/research/touch-controls.md) for what was compared and what is still open.

### Device checks still required

1. Rotate both landscape directions. Check title size, edge clearance, menu hit positions and the home indicator. For a 2778×1284 display at 3×, expect 926×428 points. Verify the full title and both login modes including Back and Connect. Check that the viewport follows any changes to safe insets.
2. Verify keyboard appearance, deletion, password masking and dismissal. Check that the selected field stays visible and the full viewport returns after dismissal. Confirm sign-in and world entry only during an authorized live test.
3. Check chat, inventory opening, panel dragging and item selection. Tap tiles at different zoom levels. Hold movement while jumping and punching. Slide one finger between the arrows, and from an arrow onto jump. Punch hits the nearest tile up to two ahead and leaves the selected tool alone.
4. Pinch with two fingers, lift one, then both. The first finger acts on contact, as in the original, so it can hit a tile before the pinch begins. No tile should change while zooming. Background and resume while moving to check cancellation.
