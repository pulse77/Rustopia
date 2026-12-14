# Growtopia 2.994 reconstruction

Standalone Growtopia 2.994 Windows client reconstruction in Rust and Bevy. The
runtime includes the title/menu flow, private-server guest login, item/media
validation, world selection and loading, avatar movement, inventory, and ordinary
block interactions. It uses the original game's asset and save formats. These
features have limited private-fixture validation; full native-client parity is
still in progress.

## GUI launcher

Double-click `GrowtopiaLauncher.exe` or `scripts/run-launcher.bat` in the workspace root.
The GUI launches the Rust client, patched native client and private server
separately, with editable Rust save/assets paths, IP:port, protocol, window size,
server ports and log paths. Settings persist between runs. See
[tools/launcher/README.md](tools/launcher/README.md) for defaults, native limitations and build
instructions.

## Run the server and client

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
for binary provenance, completed checks and remaining compatibility gaps.

Original game binaries, assets and saves are supplied separately and excluded
from this source milestone. The reconstructed source is MIT licensed; dependency
license metadata is recorded in [client/DEPENDENCIES.md](client/DEPENDENCIES.md).

Research evidence (decompiler output, assembly and packet dumps, decoder inputs,
screenshots) and the local third-party reference checkout are kept on the local
machine and excluded from this repository; see `.gitignore` for the reason.
