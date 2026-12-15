# Growtopia Windows client reconstruction

The primary target is **Growtopia 5.62 on live servers**. This standalone
Rust/Bevy client implements login, item and media validation, world selection,
movement, inventory and block interactions. Live support is experimental.

Windows 2.994 remains a historical reference and secondary compatibility
target. Private server tests help catch regressions. Live compatibility
requires separate verification against 5.62.

See the [current milestones and acceptance checks](docs/research/next-client-milestones.md)
for live verification priorities and the [item coverage report](docs/research/item-coverage.md)
for supported map layouts and device limitations.

Recovered behavior is traced with the `reverse-engineer-anything` skill and
Ghidra over the Android 2.994 library and the Windows 2.994 executable, because
those builds are far easier to read than the live one; 5.62 captures, logs and
assets remain the authority. The process and its reporting rules are in
[docs/research/reverse-engineering-workflow.md](docs/research/reverse-engineering-workflow.md).

## GUI launcher

Double-click `GrowtopiaLauncher.exe` or `scripts/run-launcher.bat` in the workspace root.
The GUI launches the Rust client, patched native client and private server
separately, with editable Rust save/assets paths, IP:port, protocol, window size,
server ports and log paths. Settings persist between runs. See
[tools/launcher/README.md](tools/launcher/README.md) for defaults, native limitations and build
instructions.

## Run the private 2.994 test setup

From this workspace root in PowerShell, start the supplied server:

```powershell
.\GrowtopiaServer\server\run.cmd --http-port 17092 --gameDir "gameFiles/Growtopia v2-994"
```

`--gameDir` selects that folder's modern `items.dat` and assets. The server
automatically converts the database in memory to the backward-compatible
version-3 network format; source files remain unchanged. Explicit `--items` and
`--assets` override those defaults. Conversion can omit unavailable texture
references; it does not establish full gameplay compatibility.

Keep the server console open, then run the rebuilt client in another console:

```powershell
.\client\target\debug\growtopia-rs.exe --server 127.0.0.1:17091 --assets "gameFiles/Growtopia v2-994"
```

Select Play Online, disable GrowID and use a guest name. Build it first if needed
with `cargo build --locked --manifest-path .\client\Cargo.toml`. The
window title is `Growtopia: Rust`; the packaged executable is
`client/dist/growtopia-rs.exe`.

See [client/README.md](client/README.md) for build, run and verification
instructions, and [docs/research/title-reconstruction.md](docs/research/title-reconstruction.md)
for title-screen provenance and remaining menu gaps.

Original game binaries, assets and saves are supplied separately and excluded
from this source milestone. The reconstructed source is MIT licensed; dependency
license metadata is recorded in [client/DEPENDENCIES.md](client/DEPENDENCIES.md).

Research evidence (decompiler output, assembly and packet dumps, decoder inputs,
screenshots) and the local third-party reference checkout are kept on the local
machine and excluded from this repository; see `.gitignore` for the reason.
