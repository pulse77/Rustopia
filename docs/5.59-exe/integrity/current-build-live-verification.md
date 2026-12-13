# Current 5.59 build: live error-49 and report-address update

Read-only Cheat Engine MCP verification, 2026-12-13. Attached process: PID
25072, `%LOCALAPPDATA%\Growtopia\Growtopia.exe`, module base
`0x140000000`, size 72,552,448. Disk SHA256:
`04b009110c620db5e935744ddb7b94834bd0683f1a2630d8f6fee71817771321`.
No memory writes, patches, breakpoints, injection, login or network send were
performed. Raw findings are in [evidence/current-build-ce-20261213.json](evidence/current-build-ce-20261213.json).

This pass follows the earlier [2.994 integrity research](../../client-integrity-research/README.md)
and the [old-5.59 comparison](README.md). It updates addresses for the current
installed build; it does not establish that any report executed or that hooks
are undetectable.

## Error 49 is the same branch

The entire old update routine moved by RVA delta `0x1B020`: old
`140b353d0` -> current `140b503f0`. The mutex sequence still supplies
`(1, 0, "Growtopia")`, calls a protected wrapper, tests the returned handle and
branches to the error-49 block when it is null.

| Purpose | Old 5.59 | Current build |
| --- | --- | --- |
| Update function | `140b353d0` | `140b503f0` |
| `Growtopia` string | `141cfb918` | `141d5fb18` |
| Mutex wrapper | `142672ead` | `14270311e` |
| Handle test | `140b35738` | `140b50758` |
| Null-handle branch | `140b3573b` -> `140b357c2` | `140b5075b` -> `140b507e2` |
| Close-handle indirect call | `[141c223c0]` | `[141c863b0]` |
| Error string | `141d08528` | `141d6c750` |
| Error-string LEA | `140b357dc` | `140b507fc` |
| Dialog wrapper | `142c3eab8` | `142d34a0c` |
| Renderer-gate global | `1422df9a0` | `14235e610` |
| Post-mutex object field | `+0x1670` | `+0x16a0` |
| Post-mutex TLS value offset | `+0x8` | `+0x38` |
| Post-mutex normal-path call | `140be7b60` | `140c02d70` |

As in the old 5.59 build, the normal path after this branch does **not** contain
the 2.994 PE-header code-range hash and reason-10 send sequence. This is a
bounded observation about this update function, not proof that no code-memory
check exists elsewhere.

## Integrity-report helpers

Two equivalent subtype-`0x19` constructors were relocated by an exact prologue
AOB match and then verified instruction-by-instruction:

| Purpose | Old 5.59 | Current build |
| --- | --- | --- |
| Primary report constructor | `140b25cd0` | `140b40be0` |
| Secondary report constructor | `140b3db50` | `140b588c0` |
| Body initializer | `140b1c540` | `140b37880` |
| Application sender | `140c3c9c0` | `140c57bb0` |
| ENet peer send | `1412a1a90` | `1412fc720` |
| ENet packet create | not listed here | `1412fb4b0` |

The report format is unchanged: outer type 4, 56-byte body, subtype `0x19` at
body+0, auxiliary value at +8, reason at +0x14, and vec2 values at +0x18/+0x20.
The peer chain remains app+`0xad0` -> client+`0x90`. The current sender also
reads packet data at packet+`0x10`, supporting the logger's inherited
`Packet559.data` offset.

Direct-call scanning found 35 calls to the primary constructor and zero to the
secondary constructor, matching the old call counts. A wider follow-up window
resolved every direct call's reason argument. Six initially unresolved sites
have immediate reasons outside the first 48-byte window; the remaining
register-supplied site at `140b0457e` uses `EBX=1`, established at `140b0451c`
with no intervening assignment. No direct reason-10 call was found. Reasons
include `0x0e`, `0x0f`, `0x10`, `0x11`, `0x12`, `0x14`, `0x15` and others.
Indirect calls and separately protected report paths remain outside this proof.
