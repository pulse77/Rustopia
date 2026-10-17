# GrowID client implementation and server limitation

Implemented on 2026-10-17 in the existing Rust client. This is client-side
registration support, not an account service or a verified account creation.

## Implemented

- The pause action sends application type2 `action|growid\n`.
- Server generic forms support `add_text_input_password` with the recovered
  printable-ASCII filter, byte-length limit and `*` mask. Submission uses the
  existing generic `dialog_return` path and raw input, including password
  confirmation fields. Field names, form text and validation remain server owned.
- `SetHasGrowID` and `GrowIDChanged` update the account flag and recovered local
  settings. Submitting a form alone does not mark an account created.
- Server-confirmed name/password changes feed the existing in-memory login
  settings and optional new-file save export. The original save is not written.
- Legacy login accepts the online menu's GrowID/password and sends `tankIDName`
  and `tankIDPass` before ordinary fields. Guest login omits both. Input rejects
  protocol delimiters/control characters; the 1024-byte bound is rewrite policy.
- The pause menu replaces Get GrowID with Store when the server sets hasGrowID.
- If no form/account callback arrives after10seconds, the client displays a
  server-support hint. This timeout and duplicate-request suppression are rewrite
  feedback policy; the original client waits silently.

See [static recovery](static-callbacks.md) for Windows function addresses,
layouts, saved Ghidra annotations, and raw evidence. No modern-server or Android
ABI assumptions were used for these callbacks.

## Native observation and blocker

Reused the user's already-open patched reference executable. Process inspection
confirmed PID29228 was running
`patched/Growtopia-v2.994-debuggable/Growtopia.debuggable.exe`; no additional
reference instance was launched. Computer Use showed the native client in TEST
with guest Pulse. The user pressed Get GrowID and reported no effect in either
client.

The existing local listener was PID6872, UDP127.0.0.1:17091, executable
`GrowtopiaServer/server/login-listener-capture.exe`. Its packet capture confirms
both native connection1 and Rust connection2 sent type2 `action|growid`.
Native packets have an additional framing byte, which is not registration data.
The listener logged `UNEXPECTED text ... action=growid` and returned no form.
The supplied `session.hpp` also explicitly blocks account login with
`Guest access only. Disable GrowID login and use a guest name.`

[Minimal capture extract](evidence/guest-listener-growid.jsonl) retains only
these request/diagnostic records. Original session:
`GrowtopiaServer/server/logs/session-2026-10-17T19-32-49.453Z-pid6872/traffic.jsonl`,
sequences340/345,365/369,401/406,414/418. No credentials were entered or captured
for this feature. The supplied listener source, data and running process were
not modified or replaced.

## Verification

`cargo test --locked`:191 passed,0failed,6ignored. Four new tests cover synthetic
registration form submission/cancellation/retry, password masking/debug redaction,
authoritative success/rename/false callbacks, malformed callbacks, missing-form
timeout, credential login bytes, guest omission and delimiter rejection.
`cargo build --locked --release` succeeded; `dist/growtopia-rs.exe` was updated.

Synthetic test forms are deliberately named `synthetic_registration`. Their
labels/field names are not claimed to be the native service's registration form.
There is no successful native registration capture, real account persistence or
matched registration-dialog runtime comparison. Completing those acceptance
checks requires a compatible server that implements registration and account
login. The current guest-only fixture cannot create an account in either client.
