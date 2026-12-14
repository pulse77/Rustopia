# Windows 5.59 ENet boundary research

Growtopia 5.62 follow-up: [2026-12-13 layout and live logger validation](current-build-validation.md)
for SHA256 `04b009110c620db5e935744ddb7b94834bd0683f1a2630d8f6fee71817771321`.
It re-verifies every observer layout and records successful real RX/TX capture
and clean Stop. Historical addresses below remain specific to the older build.

Evidence source: `Growtopia-5.59-runtime-20261013.analysis.bin` in the existing
Ghidra project `Growtopia 5.59`. Static image base is `0x140000000`. The analysis
container was built from the user-requested runtime dump, not fully unpacked or
made runnable. Original executable SHA256:
`ff625e60b9ef38d9c56b3d7bdc0d83a3560341627ea67b7cc0b482855d1544ea`.
Selected decompilations are retained in `evidence/`; conclusions also used focused
Windows disassembly. Android was not used to establish these layouts.

| Boundary | Static address | RVA |
| --- | --- | --- |
| Client initialization | 0x140a08ea0 | 0xa08ea0 |
| Application receive dispatcher | 0x140a092c0 | 0xa092c0 |
| Client update/service loop | 0x140a09810 | 0xa09810 |
| Application type reader | 0x140c39930 | 0xc39930 |
| Text-send wrapper | 0x140c3c8a0 | 0xc3c8a0 |
| Host connect | 0x1412a00e0 | 0x12a00e0 |
| Host create | 0x1412a0340 | 0x12a0340 |
| Packet create | 0x1412a0820 | 0x12a0820 |
| Packet destroy | 0x1412a08d0 | 0x12a08d0 |
| Peer receive | 0x1412a1640 | 0x12a1640 |
| Peer send | 0x1412a1a90 | 0x12a1a90 |
| Host check events | 0x1412a2030 | 0x12a2030 |
| Host service | 0x1412a2080 | 0x12a2080 |
| Event dispatch | 0x1412a2ab0 | 0x12a2ab0 |

Names are analysis identifications based on Windows instructions, call flow and
ENet correspondence. Some internal fragmentation/endian operations still pass
through obfuscated code. Identifying clean API boundaries does not recover the
complete transport implementation or establish exact upstream source identity.

The text wrapper allocates a reliable packet containing a u32 application type
followed by string bytes and a terminator, then sends on channel zero. The client
update loop services events; received application packets are dispatched before
packet destruction. The type reader checks length >=4 and reads data[0..4].

Recovered x64 layouts used in the experimental observer:

| Structure | Size | Fields |
| --- | --- | --- |
| Packet | 48 bytes | refcount u64 +0; flags u32 +8; data pointer +0x10; length u64 +0x18; free callback +0x20; user data +0x28 |
| Event | 32 bytes | type u32 +0; peer pointer +8; channel byte +0x10; event data u32 +0x14; packet pointer +0x18 |
| Peer, selected fields | partial | native connect ID u32 +0x1c; IPv4 bytes +0x24; host-order port u16 +0x28; state u32 +0x38; channel count +0x48 |

The packet allocator requests 0x30 bytes and writes the fields above. Event
dispatch and peer-receive instructions corroborate event offsets, assembled
packet ownership and channel storage. Host-connect copies the eight-byte
address into peer+0x24. These are static Windows findings; live payload and
endpoint validation remains outstanding after successful hook activation.

`tools/packet-capture/README.md` records observer tests and runtime verification.
The first live preflight validated all three function fingerprints. Two Start
attempts returned observer status 17 and no packets. The diagnostic retry
established MinHook `MH_ERROR_MEMORY_PROTECT`, with Windows last-error 5 recorded
after the API. Administrator control is available through normal UAC, and an
elevated read-only diagnostic found original bytes still intact after the first
failure. A later in-process explicit-API attempt also failed, but external
protection transitions enabled successful Start on PID 35708 with restoration
of temporary protections. Attribution to VMProtect is unproven. Live traffic
and clean Stop validation are the next acceptance steps; see protection-probe.md.

## Later recorded gameplay evidence

The user's separate `20261014T225447848Z-pid24316` recording was analyzed on
2026-10-15 in [the modern packet interaction reference](../../5.59-packets/20261014T225447848Z-pid24316/README.md).
It contains 883 retained application packets covering gameplay and world/menu
flows. This establishes captured traffic at the boundary; the recording reports
five dropped records and has no clean stop. Earlier preflight limitations above
remain the historical result of those earlier tests.
