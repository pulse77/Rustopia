# Outgoing integrity-report filter

Implemented 2026-10-14 in `tools/packet-capture/`. While the send hook is installed,
an outgoing packet with readable little-endian outer type4 and byte subtype19
is suppressed before original `enet_peer_send`, regardless of report reason.
This rule includes identifiable five-byte prefixes. Packets shorter than five
bytes or with unreadable headers/prefixes are forwarded without classification.
No receive path is filtered.

Suppression is independent of capture queue/disk/allocation success. Each
suppressed attempt increments `suppressed_integrity`; successfully captured
attempts carry `suppressed:true`, with the original attempted bytes in the blob.
Return0 emulates successful consumption; Windows entry last-error is restored.
Packets with reference_count0 are destroyed through the recovered native
`1412a08d0` function; packets with existing references remain owned by those
references. Source Windows decompilation established its free callback at +0x20,
data at +0x10, flags bit4 controlling data ownership, and the game's allocator
free for packet storage. The DLL now verifies this function's 32-byte prefix:
`4885c97434534883ec20488b4120488bd94885c07402ffd0f6430804750e488b`.
No foreign allocator is used to free production ENet allocations.

The synthetic Windows fixture exercises actual MinHook-installed entry detours:
reason10 and reason8 suppression, shared reference preservation, short-prefix
suppression, truncated/type/subtype passthrough, incoming subtype19 passthrough,
last-error preservation, cleanup, and original send restoration after Stop.
An initial rapid fixture burst passed hook assertions but lost capture records
through the existing intentionally nonblocking queue. Fixture calls are now
paced to allow the writer to drain; production queue behavior is unchanged.

Final fixture: `20261014T224817734Z-pid25664-fixture`, external protection mode.
Executable exit0 and `inspect_capture.py --fixture` both passed: 13 records,
11 packets, 2 events, 300236 blob bytes, 4 suppressed attempts, zero capture
drops/invalid records/write errors. Blob SHA256:
`cbb6018d7a688fad30fb24728e7e1b533233951be4f35d8c5e41e025e3092626`.
Raw captures remain under `%LOCALAPPDATA%/GrowtopiaRewrite/analysis/5.59-packets`.

Build output: `tools/packet-capture/build-filter/gt559_logger.dll`; generated manifest
records its hash, suppression policy and native destructor fingerprint. Build,
standard capture controller and administrator capture wrapper default to this
directory. Existing loaded DLLs are unchanged. This pass ran only the synthetic
fixture and did not attach the new DLL to Growtopia, induce a live report, or
verify server behavior. Filtering this report family does not establish coverage
of other reporting channels or other integrity enforcement.
