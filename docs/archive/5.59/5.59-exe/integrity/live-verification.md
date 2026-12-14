# Scoped live CE verification

2026-10-14 follow-up. Cheat Engine MCP is now reachable. Before target reads,
CE reported PID **29384**, main-module path
`%LOCALAPPDATA%\Growtopia\Growtopia.exe`, x64,
base `0x140000000`, size 69,275,648. Disk SHA256 was independently rechecked:
`ff625e60b9ef38d9c56b3d7bdc0d83a3560341627ea67b7cc0b482855d1544ea`.
The live module base equals the Ghidra preferred base in this process;
`runtime = base + (Ghidra VA - 0x140000000)`. Future sessions must reverify it.
Capture UTC time is retained in `evidence/live-ce-20261014.json`.

## Live observations

All four bounded module string scans returned one exact NUL-terminated match:

| String | Live VA | RVA |
| --- | --- | --- |
| Internal memory error 49 | 141d08528 | 1d08528 |
| NET_GAME_PACKET_APP_INTEGRITY_FAIL | 141cfb118 | 1cfb118 |
| integrity_check | 141d8a918 | 1d8a918 |
| IntegrityCk | 141d8c0c0 | 1d8c0c0 |

Read-only comparisons against the hash-verified historical main-image snapshot
are byte-identical for all six scoped ranges: update function `140b353d0`
(1194 bytes), report helpers `140b25cd0` and `140b3db50` (199 bytes each),
rolling hash `141264f40` (107 bytes), protected wrapper `142672ead` (90-byte
sample), and the error-string LEA at `140b357dc` (7 bytes).
This verifies code correspondence at the inspected ranges; it does not
establish that a report path executed or that all executable memory is identical.

The live enum-name construction also retains its adjacent value `0x19` and
reference to the APP_INTEGRITY_FAIL label. The live error-49 branch disassembles
as arguments `(1,0,Growtopia)`, protected call, `TEST RAX,RAX`, then
`JE 140b357c2`, consistent with the earlier snapshot evidence.

## Two misleading integrity strings resolved

Live pointer-table reads at `141d84c38` and `141d859f0` point to
`integrity_check` and `IntegrityCk` respectively. Live neighboring strings put
the former among `index_info`, `index_list`, `journal_mode`, and related database
settings, and the latter among `SqlExec`, `ParseSchema`, `DropTable`,
`DropTrigger`, `RowSetAdd` and other bytecode names.

This identifies the strings as embedded SQLite database pragma/opcode material,
not evidence of the game's executable-memory detector. SQLite's primary
[opcode documentation](https://www.sqlite.org/opcode.html) explicitly identifies
IntegrityCk as implementing the integrity_check pragma; its
[pragma documentation](https://www.sqlite.org/pragma.html#pragma_integrity_check)
describes database consistency validation. No code-check connection should be
inferred from these two names.

## What live access changes

The packed disk executable lacks the normal game's code bytes in its `.text`
raw mapping. Startup makes much ordinary game code and data available in process
memory. The prior full dump already captured these bytes; CE provides current,
focused reads without another full dump. This pass did not decode these functions
with a rolling window/key. The recovered rolling **hash** is a game data/checksum
routine, not the deobfuscator. The earlier packed-entry rolling-key investigation
was separate and did not devirtualize the entire protector.

The sampled wrapper is still obfuscated in live memory and exactly matches its
historical snapshot. Live access therefore exposes ordinary unpacked code but
does not automatically turn protected/virtualized wrappers into straightforward
native API calls. The specific old checksum-mismatch -> reason10 trigger remains
unresolved; no ban request, integrity failure or hook-detection outcome was
induced or observed.

## CE tool limitations established from its installed source

Initial string AOB scans returned zero because this bridge defaults
`aob_scan_module` to executable pages (`+X`). Repeating with an empty protection
filter includes readable data pages and finds all four strings. These first
zero results were not evidence that strings were absent.

`find_references` returned zero for error49 even though its LEA was verified
directly. Installed `ce_mcp_bridge.lua::cmd_find_references` searches literal
little-endian address bytes on executable pages; it does not decode RIP-relative
LEA references. Thus its name overstates coverage for this x64 target.

Raw evidence is in `live-ce-20261014.json`, `live-ce-tables-20261014.json` and
`live-snapshot-comparison.json`. `compare_live_capture.py` reproduces the retained
byte comparisons; it does not access a live process. All target operations were
read-only: no injection, patch, debugger breakpoint, login or network send.
