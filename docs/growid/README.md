# GrowID client and in-memory server fixture

Implemented on 2026-10-17 in the existing Rust client and the supplied local
server fixture. This provides account creation for local testing; it is not a
production account service and accounts last only until the server stops.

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
  protocol delimiters/control characters and enforces the native 18-byte field
  limit. See the complete [login and authentication flow](../login-flow/README.md),
  including discovery, consent/meta forwarding and fixture validation.
- The pause menu replaces Get GrowID with Store when the server sets hasGrowID.
- The private server now presents a registration form, validates the name and
  password fields, keeps a case-insensitive account map in process memory, and
  authenticates subsequent GrowID logins. A stable fixture user ID is retained
  for each registered name.
- Traffic captures mask GrowID, username, password, and verification fields in
  both decoded text and raw packet hex. Server log lines redact these fields too.
- If no form/account callback arrives after10seconds, the client displays a
  server-support hint. This timeout and duplicate-request suppression are rewrite
  feedback policy; the original client waits silently.

See [static recovery](static-callbacks.md) for Windows function addresses,
layouts, saved Ghidra annotations, and raw evidence. No modern-server or Android
ABI assumptions were used for these callbacks.

## Native observation and fixture status

Reused the user's already-open patched reference executable. Process inspection
confirmed PID29228 was running
`patched/Growtopia-v2.994-debuggable/Growtopia.debuggable.exe`; no additional
reference instance was launched. Computer Use showed the native client in TEST
with guest Pulse. The user pressed Get GrowID and reported no effect in either
client.

The previous local listener was PID6872, UDP127.0.0.1:17091, executable
`GrowtopiaServer/server/login-listener-capture.exe`. Its packet capture confirms
both native connection1 and Rust connection2 sent type2 `action|growid`; it
logged `UNEXPECTED text ... action=growid` and returned no form. The new server
binary was built as `login-listener-growid.exe` and is running on the same local
address/ports with the in-memory registry enabled. The earlier session log was
left intact.

[Minimal capture extract](evidence/guest-listener-growid.jsonl) retains only
these request/diagnostic records. Original session:
`GrowtopiaServer/server/logs/session-2026-10-17T19-32-49.453Z-pid6872/traffic.jsonl`,
sequences340/345,365/369,401/406,414/418. That old listener did not receive
registration fields. The new session records the form submission and login
exchange with credential values masked.

## Verification and limits

`cargo test --locked`:191 passed,0failed,6ignored. Four client-side tests cover
synthetic registration form submission/cancellation/retry, password
masking/debug redaction, authoritative success/rename/false callbacks, malformed
callbacks, missing-form timeout, credential login bytes, guest omission and
delimiter rejection. The account server was rebuilt successfully with the new
registration and authentication handlers. In a live Rust-client session, the
user confirmed that **Get GrowID** displayed the form and submitted a test
account. The capture records the `dialog_return` with credential values masked,
the `SetHasGrowID` callback, and the server's `GROWID_CREATE` event. A fresh
connection then sent masked `tankIDName` and `tankIDPass` fields and was accepted
as the same GrowID. The account remains in memory while this server process
stays running.

Synthetic test forms are deliberately named `synthetic_registration`. Their
labels/field names are not claimed to be the native service's registration form.
The account map stores plain passwords in RAM by explicit request for a trivial
local fixture. Do not expose this server outside loopback. There is no disk
persistence; stopping it deletes all test accounts. World inventory is not
attached to account records. Registration and reauthentication are verified
with the rebuilt Rust client and local fixture; acceptance by the patched native
reference client remains unverified.
