# Growtopia 5.59 recorded interaction reference

Analyzed 2026-10-15. This report documents the supplied **modern Windows 5.59 runtime capture** as authority for the packets it contains. It does not replace the Windows 2.994 behavior authority for the reconstruction, and no 2.994 compatibility is claimed. No game, server, remote endpoint or live process was launched or contacted for this investigation.

## Read the interaction reports

- [Movement, running, jumping and respawn](movement.md): every movement sample, flag combinations, positions, velocities, transmission timing and the delayed respawn sequence.
- [Wrench, self menu, signs and lock permissions](dialogs-and-locks.md): exact request strings, complete observed dialog fields, sign serialization, public/private lock changes, trash and drop dialogs.
- [Tiles, inventory, seeds and dropped objects](tiles-inventory-and-objects.md): placement, punch damage, destruction, planting, splicing, harvest, pickup requests and inventory changes.
- [Connections, worlds, chat coverage and other actions](worlds-and-other-actions.md): login/redirect shape, world validation, failed and successful joins, exit, skin color, store browsing, incoming chat and background packet families.
- [Wire format and full packet inventory](wire-format.md): application envelope, shared binary header, VariantList encodings, trailers and every observed packet family.

“Exactly” here means reproducible captured bytes and their observed sequence. An action interpretation, unknown field, absent request or unverified correlation is identified explicitly. A network capture cannot by itself prove local keyboard input, collision code, animation, complete server rules or all possible parameter values. Sequence adjacency is temporal evidence, not a server-side causal trace.

## Capture identity and integrity

Source directory: `%LOCALAPPDATA%\GrowtopiaRewrite\analysis\5.59-packets\20261014T225447848Z-pid24316`.

| Source | Bytes | SHA-256 |
|---|---:|---|
| `events.jsonl` | 405888 | `c877b11fed76542fc9971bf1e9b1a2155a4ad7ba882049b00bee09d7f4c965cc` |
| `packets.bin` | 255923 | `d6f446c16854d8688959a5523f4eb91036a3ae96c1edabf0c308d95ca5aaa4ff` |

The session header records PID 24316, module base `0x140000000`, QPC frequency 10000000 Hz, `fixture:false`, and executable hash `ff625e60b9ef38d9c56b3d7bdc0d83a3560341627ea67b7cc0b482855d1544ea`. The login advertises `game_version|5.59` and `protocol|227`. These bind the retained recording; they are not current process addresses. The directory timestamp is a producer label; event timing comes from QPC, not a recovered absolute UTC packet clock.

There are **889 sequenced records: 883 packets (321 TX, 562 RX) and six connection events**. Retained sequences are exactly 1–889, blob ranges are contiguous, declared and captured valid lengths agree, and all 255923 payload bytes are referenced. All 883 packets use channel zero; all TX calls report result zero, all RX calls report result one. A successful send API result does not prove delivery or server acceptance.

The final record is **stats, not stop**. It reports 889 written, **five dropped**, zero invalid, zero write errors and zero suppressed integrity reports. The capture policy enabled suppression, but no suppressed report is recorded. The first nonzero drop counter appears after sequence 447 at QPC 9118497076732, about +102.2205567 s. Missing records have no assigned retained sequence, so contiguous sequence numbers do not negate dropped traffic. The final stats clock is +170.6288799 s; the last retained connection event is +167.6850728 s. This is a valid retained prefix, not a cleanly completed or lossless session.

The existing strict `packet-capture/inspect_capture.py` deliberately rejects this recording because it requires a stop record. [analyze.py](analyze.py) validates the retained prefix without relaxing the byte/sequence checks or hiding this limitation.

## Reproducible evidence

Run from the repository root:

```powershell
python docs/5.59-packets/20261014T225447848Z-pid24316/analyze.py
python docs/5.59-packets/20261014T225447848Z-pid24316/retain_evidence.py
python docs/5.59-packets/20261014T225447848Z-pid24316/dialogs-retain.py
python docs/5.59-packets/20261014T225447848Z-pid24316/tiles-decode.py
python docs/5.59-packets/20261014T225447848Z-pid24316/movement-evidence.py '%LOCALAPPDATA%\GrowtopiaRewrite\analysis\5.59-packets\20261014T225447848Z-pid24316' 'docs/5.59-packets/20261014T225447848Z-pid24316'
```

[capture-summary.json](evidence/capture-summary.json) retains identity, hashes, counters and family counts. [packet-index.csv](evidence/packet-index.csv) indexes **all 889 records** by sequence, original JSONL line, QPC, elapsed time, direction, connection, blob offset, length, type/subtype, callback/action, transport flags, result and packet digest. [update-headers.json](evidence/update-headers.json) contains every **813** binary update header. [world-structure.json](evidence/world-structure.json) retains the bounded modern map structure and extra-bearing tiles. Feature reports link their more specific evidence.

Raw login credentials, redirect tokens, encrypted spawn identifiers, account-derived strings and unrelated chat prose remain in the user's original local capture. The optional `--local-output` decoder output contains private raw text and callbacks and must not be published. Committed evidence contains structural projections and selected interaction payloads; supplied inputs remain unchanged. The scripts are MIT licensed reconstruction source. This investigation used local packet parsing and existing source/static-analysis notes; REA/Ghidra did not return new decompilation evidence in this pass.

Verification completed: regenerated the shared, dialog, tile and movement evidence; checked all889 index records against source metadata, all813 retained raw headers against original blob slices, all215 movement samples against the shared decoder and all93 tile records against source headers. All461 VariantLists consume exactly their declared extensions; both6000-tile maps reconcile to bounded streams plus explicitly unknown36-byte suffixes. Checked local report links and excluded captured literal login/redirect/spawn secrets. Final input hashes remain identical to the table above. These checks validate the documentation/extraction, not unobserved runtime behavior.

## Coverage and next evidence needed

Observed: movement/jump-associated state changes, manual respawn, sign editing, self wrench menu, lock public/private changes, ordinary placement/punching/destruction, seed planting/splicing, harvest, three pickups, trash/drop, clothing removal, gazette dismissal, store open/category/close, skin color, world selector, name validation, two failed joins, a successful new-world join and quitting.

**Outgoing chat sending is not observed:** neither `action|input` nor an outgoing chat callback occurs. No claim is made about its exact modern request. Incoming broadcasts, server console messages and seed-related talk bubbles are observed. General trade, other-player wrench, arbitrary equipment changes, door traversal, world deletion, ownership transfer, store purchase and arbitrary lock types are also not established by this recording.

Remaining uncertainties include exact movement-bit meanings, modern map prelude/suffix semantics, some update subtypes, signedness of Variant tag 10, full native item-cache contents, dropped-record effects and absence of a clean stop. Use a subsequent labeled, cleanly stopped capture for outgoing chat and isolated actions; static/runtime investigation is required before assigning unresolved field meanings or transferring modern layouts into the 2.994 implementation.
