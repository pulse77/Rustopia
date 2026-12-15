# Local 2.994 test setup

These instructions assume a development workspace with the private server,
game files and any prebuilt executables supplied separately. A source checkout
alone does not include them. Run commands from the repository root.

## GUI launcher

Double-click `GrowtopiaLauncher.exe` or `scripts/run-launcher.bat` in the workspace root.
The GUI launches the Rust client, patched native client and private server
separately, with editable Rust save/assets paths, IP:port, protocol, window size,
server ports and log paths. Settings persist between runs. See
[tools/launcher/README.md](../tools/launcher/README.md) for defaults, native limitations and build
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

Keep the server console open, then build and run the client in another console:

```powershell
cargo build --locked --manifest-path .\client\Cargo.toml
.\client\target\debug\growtopia-rs.exe --server 127.0.0.1:17091 --assets "gameFiles/Growtopia v2-994"
```

Select Play Online, disable GrowID and use a guest name. The
window title is `Growtopia: Rust`; the packaged executable is
`client/dist/growtopia-rs.exe`.

See [client/README.md](../client/README.md) for build, run and verification
instructions, and [docs/research/title-reconstruction.md](research/title-reconstruction.md)
for title-screen provenance and remaining menu gaps.
