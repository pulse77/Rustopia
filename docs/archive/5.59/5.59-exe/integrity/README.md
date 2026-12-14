# 5.59 integrity reporting compared with 2.994

Current-build follow-up: [2026-12-13 live address update](current-build-live-verification.md)
for SHA256 `04b009110c620db5e935744ddb7b94834bd0683f1a2630d8f6fee71817771321`.
The historical addresses below remain specific to the older `ff625e60...` build.

Investigation: 2026-10-14. The user confirmed **5.59**, correcting “5.994”.
Ghidra project identity is `Growtopia 5.59`. Explicit Windows source program:
`Growtopia.exe`; explicit decoded analysis program:
`Growtopia-5.59-runtime-20261013.analysis.bin`. Android was not used to infer
Windows layouts or behavior.

The installed source at `%LOCALAPPDATA%/Growtopia/Growtopia.exe` still hashes to
`ff625e60b9ef38d9c56b3d7bdc0d83a3560341627ea67b7cc0b482855d1544ea`.
Decoded evidence comes from the user's **historical** 2026-10-13 20:11:11 UTC
full dump, PID 36812, module base `0x140000000`, mapped-image SHA256
`3630c73a0e271510f56a2cad1b90b6d229e8e9004c4b9610512f2b815f214d32`.
These are snapshot identities, not current-process facts. See
[runtime-verification.md](../runtime-verification.md) for provenance.
All addresses below are static/preferred-base VAs.

## Result

The same **application integrity failure report** is present, with the same
outer type 4, subtype `0x19`, 56-byte body and reason field at body+0x14.
The name `NET_GAME_PACKET_APP_INTEGRITY_FAIL` is explicitly associated with
value `0x19` by the enum-name constructor at `1400841b0`; this is stronger
evidence than merely finding the string. Two equivalent report constructors
were recovered at `140b25cd0` and `140b3db50`.

The specific old **loaded-code checksum mismatch -> reason 10** path was
**not located**. In the recovered 5.59 update function it no longer occupies
the position immediately following the mutex/error-49 branch. This does not
establish that code integrity checking was removed globally or that our
injected observer cannot be detected.

The user identifies these reports as ban requests. Client evidence establishes
the report format and attempted sends; server-side ban policy, actual delivery
and sanctions were not observed in this pass.

## Error 49 anchor and changed update function

Raw snapshot bytes contain `Internal memory error 49` at `141d08528`.
Ghidra defined-string searches initially returned no match because the bytes
were not defined as strings. A raw RIP-relative LEA scan locates its reference
at `140b357dc`, inside the exception-directory range
`140b353d0..140b3587a`. That justified creating the analysis function in the
separate snapshot program, followed by decompilation and assembly inspection.

At `140b35724..140b3573b`, the code supplies `(1,0,"Growtopia")` to protected
wrapper `142672ead`, then executes `TEST RAX,RAX; JZ 140b357c2`.
The failure block invokes an application helper and passes error 49 to
protected wrapper `142c3eab8`. The nonzero path calls the captured imported
function pointer at `141c223c0` with the returned handle. Correspondence with
the old OpenMutex/error-dialog path is strong, but the protected wrappers
were not fully devirtualized here; the exact underlying API resolution is
not independently proved in this pass.

The following normal path tests GameLogic+0x1670 and +0x110 and invokes
`140be7b60`; it does not contain the old PE-header code-range hash and reason-10
send sequence. The earlier renderer gate is still present at `140b354fd`,
reading global `1422df9a0`. A bounded raw RIP-reference candidate scan found
only this read, not a setter; indirect/protected references remain possible.
Decompiler output has stack-analysis warnings around protected calls, so
assembly is retained and takes precedence over the inferred stack variables.

## Report serialization and callers

At `140b25cd0` (and equivalent `140b3db50`), assembly/decompilation establish:

| Body offset | Written value |
| --- | --- |
| +0 | subtype `0x19` |
| +8 | fifth argument, caller-provided auxiliary value |
| +0x14 | fourth argument, reason/discriminator |
| +0x18/+0x1c | first vec2 |
| +0x20/+0x24 | second vec2 |

Other body fields are cleared. The helper calls
`140c3c9c0(4, body, 0x38, 0, peer, 1)` using app+0xad0 then client+0x90 for
the peer. The sender allocates body length+5 bytes, prefixes outer type 4,
copies the body after its four-byte prefix and calls recovered ENet sender
`1412a1a90(peer, 0, packet)`. Its flag argument is 1; the extra trailing
allocation byte's value is not established here. No packet was emitted by
this investigation.

The snapshot-wide direct `E8 rel32` candidate scan finds **35 calls** to
`140b25cd0` and **zero direct calls** to `140b3db50`. This does not exclude
indirect calls. No immediate reason-10 assignment was identified in the
reviewed direct report callsites; one reason is register-supplied, and this
is not an exhaustive argument/data-flow proof.

`140aea760` contains numerous concrete state-consistency checks and reports:
reason `0x14`, for example, follows a >0.2 discrepancy between an avatar float
at +0x1f4 and a value derived from +0x1ec/+0x1f8. Reason `0x15` similarly
checks +0x1e4 against +0x1dc/+0x1e8. Other recovered reasons include
0x0e, 0x0f, 0x10, 0x11 and 0x12. These checks latch an avatar reason field
at +0x288 and use rate gate `140ada5f0` (deadline at avatar+0x10c).
Their exact gameplay meanings are not all named/verified. This demonstrates
that subtype `0x19` is a family of integrity reports, not exclusively a
code-section checksum report.

The old rolling hash algorithm also survives at `141264f40`: seed
`0x55555555`, 32-bit rotate-left five plus byte. Fifteen direct call candidates
were found; reviewed examples hash strings or loaded data, not the old PE
code-range baseline. Algorithm identity alone does not prove a code checker.

## Cheat Engine and verification limits

Both `mcp__cheatengine__get_process_info` and `mcp__cheatengine__ping` returned
`Cheat Engine Bridge (v12/v99 pipe) is not reachable` in this chat. Read-only
OS inventory nevertheless showed `CE_MCP_Bridge_v99` and CE PID 2780.
The user reports successful bridge calls from another chat. The reason for
this session's failure is unresolved; pipe presence alone does not establish
that this MCP client can connect. No CE attachment, live process-memory read,
breakpoint, hook activation, authentication or network request was performed.

REA skill supplied the investigation workflow; behavioral evidence was
returned by Ghidra MCP and read-only snapshot scripts. New analysis functions
and verified annotations were applied only in the derived snapshot program.
Two explicit save attempts returned `Unable to lock due to active transaction`;
their persistence in the Ghidra project is therefore not confirmed. Raw evidence
is committed here independently. The supplied executables, dump and original
asset bytes were preserved.

`scan_snapshot.py` reproduces hash-verified raw anchor searches, RIP-LEA
candidates, direct calls and renderer-flag reference candidates. Raw results,
decompilation and assembly are retained in `evidence/`.

Remaining acceptance gap: establish the current protected code-modification
detector and its connection to reporting, if present, and observe matched
runtime behavior. These findings do **not** establish that DLL injection or
the existing ENet hooks are safe from detection. No bypass was implemented.
