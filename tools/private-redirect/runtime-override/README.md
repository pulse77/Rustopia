# Runtime login override for the real 5.63 client

Prototype for `docs/research/login-flow/5.63-runtime-login-override.md`. Redirects the
**real, installed** `Growtopia.exe` to a private server using the client's own
`server=`/`port=`/`loginurl=` command-line fields — no hosts-file edit, no certificate
installed to any Windows trust store, no system-wide environment variable, no DLL.

This is separate from `tools/private-redirect/{setup.ps1,undo.ps1}` (the hosts-file +
locally-trusted-CA approach from the earlier plan) — that one is untouched. The two are
alternative, not combined; don't run both against the same login host at once.

## What it does

1. `generate-test-cert.ps1` makes a throwaway self-signed leaf certificate (IP SAN
   `127.0.0.1`) under `out/`. Nothing is installed to any certificate store; the private
   key never leaves `out/`.
2. `mock_login_page.py` is a tiny local HTTPS server standing in for the real web-login
   page: any URL without `validate` in it returns a stub "dashboard" that immediately
   redirects (client-side) to a `validate` URL; any URL with `validate` in it returns the
   literal success JSON as the page body.
3. `launch-real-client.ps1` starts the mock page, then launches your installed
   `Growtopia.exe` with `server=127.0.0.1 port=<port> loginurl=127.0.0.1`, setting
   `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--ignore-certificate-errors-spki-list=<pin>` only
   on that one child process (via `ProcessStartInfo.EnvironmentVariables`) so the
   certificate bypass never touches your shell, other processes, or the system.

## Usage

```powershell
.\generate-test-cert.ps1
.\launch-real-client.ps1 -ServerPort 17236
```

Override `-GrowtopiaExe` if it's not at the default `%LOCALAPPDATA%\Growtopia\Growtopia.exe`.

## What I verified vs. what I didn't

- Verified (see the research doc §2–3): the client's own decompiled code applies these
  three argv fields last, and `server=` makes it skip the live discovery request; the
  Chromium cert-bypass flag combination works against a disposable local HTTPS listener
  with headless Edge; the mock page's dashboard→validate redirect chain produces exactly
  the bare JSON as `document.body`'s content, confirmed with headless Edge
  (`--dump-dom`).
- **Verified against the real installed 5.63 client on 2026-12-28.** The mock page supplies
  the synthetic token, the client sends `ltoken|...`, and the server replies with
  `OnSendToServer` (`lmode=1`), then accepts the transfer login. The client joined the `TEST`
  world on the tracked server in `server/`; see section 9 of
  `docs/research/login-flow/5.63-runtime-login-override.md`.
  - Do not send `lmode=2` on this first redirect. The client then skips loading `items.dat` and
    crashes when it joins a world.
  - A normal real login still writes the real game save/cache (as any launch does), so back
    up `%LOCALAPPDATA%\Growtopia\save.dat` first if the contents matter to you.
  - Known gap: the client checks its installed files against `items.dat` and fetches any
    mismatch over HTTPS, which the server cannot serve yet. If it waits at "Logging on", close
    the game and look for "We'll need to update N files" in `%LOCALAPPDATA%\Growtopia\log.txt`.
  - Whether `--ignore-certificate-errors-spki-list` accepts a pin whose certificate's SAN
    does not match the hostname/IP was not isolated; `generate-test-cert.ps1` gives the
    leaf an IP SAN for `127.0.0.1` to stay on the tested path.

## Cleanup

Nothing persists outside this folder's `out/` directory and the one background
`mock_login_page.py` process the launcher starts (its PID is printed; stop it with
`Stop-Process -Id <pid>` when done). `generate-test-cert.ps1` explicitly removes its
intermediate `Cert:\CurrentUser\My` entry after exporting, so no certificate store is left
holding this key.
