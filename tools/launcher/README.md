# Growtopia GUI launcher

Double-click `GrowtopiaLauncher.exe` in the workspace root, or run
`scripts/run-launcher.bat`. The batch file builds the launcher if the EXE is missing.
Keep the executable in the workspace root so its relative paths resolve correctly.

The launcher is a small MIT-licensed C# Windows Forms app using the Windows
.NET Framework. There are no additional packages to install or redistribute.

## Controls and defaults

- **Rust client:** packaged `client/dist/growtopia-rs.exe`, original
  `gameFiles/Growtopia v2-994` assets/items, `%LOCALAPPDATA%/Growtopia/save.dat`,
  `127.0.0.1:17091`, protocol `5.62` for new settings, `1024x768`, and the connect screen.
  When the installed client has a catalog and title texture, the 5.62 profile
  selects `%LOCALAPPDATA%/Growtopia` and its `cache/items.dat` on both tabs.
  Switching to 2.994 restores the workspace defaults for those standard paths.
  Custom paths remain editable. Existing saved 2.994 selections are retained.
  See the [multiplayer guide](../../docs/archive/5.59/5.59-packets/20261213T050929569Z-pid1240/README.md)
  for the two-world configuration.
  Advanced fields expose modern login/transfer template paths, skin color,
  a new save export file, and additional Rust command-line arguments.
- **Native client:** only
  `gameFiles/patched/Growtopia-v2.994-debuggable/Growtopia.debuggable.exe`, with its own
  directory as the working directory. An existing native instance prevents a
  second launch. The displayed native save path is informational: the native
  helper uses the LocalAppData shell folder, as recovered in
  [title-save.md](../../docs/research/title-save.md). No native custom-save or endpoint flag
  has been established. Native discovery uses the existing native configuration.
- **Private server:** UDP `17091`, HTTP `80`, original game assets/items and
  `GrowtopiaServer/server/logs`. HTTP `0` disables discovery. The server assets,
  optional items override and capture folder are editable. **Use port in Rust**
  updates the Rust endpoint for the next launch.

**Start server** prepares the existing capture fixture and builds if stale,
then starts it or reuses the matching listener. **Rebuild + start** rebuilds a
stopped server. **Stop server** uses its graceful stop-request file. Other
processes on the selected ports are left alone. Operations run in the background
and report readiness/errors in the activity area. Bootstrap output is retained
as `launcher-*.stdout.log` and `launcher-*.stderr.log` in the selected log folder;
session/packet logs remain in their session directories. Stop before changing
server options. Use the same port and capture folder when stopping an instance.

Closing the launcher leaves clients and server running. Start buttons operate
independently. Closing is deferred during an active server operation.

Settings are saved to `%LOCALAPPDATA%/GrowtopiaRewrite/launcher-settings.xml`
on launch, explicit Save, and close. Restore defaults changes the fields; Save
keeps them. Only paths and option values are stored, not save/login-file contents.
Extra arguments are saved verbatim; use login-file paths for login data.
The Rust client keeps its source save read-only; native normal use may update
its native save. Save export refuses any existing destination.

## Build

From the workspace root:

```powershell
.\tools/launcher\build.ps1
```

Uses the .NET Framework compiler included with Windows to produce
`GrowtopiaLauncher.exe`. Build Rust separately with `scripts/release/package.ps1`.
First-time server builds require the fixture's existing GCC/G++ toolchain.

## Verification (2026-10-17)

Compiled the launcher, inspected its running GUI using Windows computer-use,
and launched the packaged Rust client through its Launch button. Verified the
process and configured command line. Started the supplied server through the GUI,
observed readiness on UDP `127.0.0.1:17091` and HTTP `80`, and stopped it gracefully
through the GUI. Both operations reported success and the listener exited.
No automated test cases were added. The native launch action was inspected but
not executed during this change. No native authentication or gameplay parity
claim is made. Supplied executables, assets and saves were not edited.

Windows Forms guidance was retrieved through Context7 from Microsoft's
[resizable forms](https://learn.microsoft.com/en-us/dotnet/desktop/winforms/controls/how-to-create-a-resizable-windows-form-for-data-entry),
[folder pickers](https://learn.microsoft.com/en-us/dotnet/desktop/winforms/controls/how-to-choose-folders-with-the-windows-forms-folderbrowserdialog-component),
and [thread-safe calls](https://learn.microsoft.com/en-us/dotnet/desktop/winforms/controls/how-to-make-thread-safe-calls)
documentation.
