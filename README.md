# Growtopia 2.994 reconstruction

Standalone Windows client reconstruction in Rust and Bevy. The v1 milestone
implements the title screen and offline menu flow using the original game assets
and save formats. The current client also implements private-server guest login,
item/media validation and the world-selection response. World loading and
gameplay remain the next phase.

## Run the server and client

From this workspace root in PowerShell, start the supplied server:

```powershell
.\GrowtopiaServer\server\run.cmd --http-port 17092 --gameDir ".\Growtopia v2-994"
```

`--gameDir` selects that folder's modern `items.dat` and assets. The server
automatically converts the database in memory to the backward-compatible
version-3 network format; source files remain unchanged. Explicit `--items` and
`--assets` override those defaults. Conversion can omit unavailable texture
references; it does not establish full gameplay compatibility.

Keep the server console open, then run the rebuilt client in another console:

```powershell
.\title-client\target\debug\growtopia-title.exe --server 127.0.0.1:17091 --assets ".\Growtopia v2-994"
```

Select Play Online, disable GrowID and use a guest name. The client currently
stops after receiving world selection. Build it first if needed with
`cargo build --locked --manifest-path .\title-client\Cargo.toml`.

See [title-client/README.md](title-client/README.md) for build, run and verification
instructions, and [docs/title-reconstruction.md](docs/title-reconstruction.md)
for binary provenance, completed checks and remaining compatibility gaps.

Original game binaries, assets and saves are supplied separately and excluded
from this source milestone. The reconstructed source is MIT licensed; dependency
license metadata is recorded in [title-client/DEPENDENCIES.md](title-client/DEPENDENCIES.md).
