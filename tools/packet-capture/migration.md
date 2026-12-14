# Migration: Growtopia 5.59 → 5.62

This is a retrospective of the packet-capture retarget, not a deployment guide. The 5.62 label identifies the exact executable tested; it does not imply compatibility with every 5.62 build.

## What changed, in order

1. **Identified the new executable.** Recorded its SHA-256 (`04b009110c620db5e935744ddb7b94834bd0683f1a2630d8f6fee71817771321`) and image size (72,552,448 bytes). Kept the older 5.59 evidence separate rather than overwriting it.
2. **Re-established correspondence with the old build.** Compared instruction fingerprints and surrounding code at the ENet send and receive boundaries. Each checked fingerprint had one match. The relevant functions moved, so this was an address retarget, not a protocol rewrite. Unique matches established correspondence; they did not establish that capture worked.
3. **Checked the data layouts independently.** Compared the current instructions that populate and consume packet, event, and selected peer fields against `capture_abi.h`. The observed sizes and offsets agreed, so the header did not change.
4. **Updated the version-dependent configuration.** Synchronized the executable identity and target metadata in the logger, build manifest generator, and controller checks. Rebuilt all six existing build directories and regenerated their manifests. Independently hashed the selected DLL to identify the exact artifact tested.
5. **Validated in stages.** The native fixture and PowerShell controller smoke checks passed. The recorded live session then showed 67 packets (55 RX, 12 TX) and five connection events with zero reported drops, invalid records, or write errors. After Stop, all three original hook fingerprints were independently rechecked. This was one session on one build, not full protocol coverage.
6. **Corrected the version label.** Updated current-build documentation to 5.62. This first correction changed documentation only and did not rename or rebuild the binary.
7. **Renamed and rebuilt the actual artifacts.** Renamed the CMake targets,
   `gt562_logger.dll`, `gt562_capture_fixture.exe`, exported `Gt562*` entry
   points, internal `*562` layout/type names, fixture handshake, console title,
   and controller/diagnostic references. Rebuilt all six variants and verified
   every manifest hash. The renamed filtered fixture and PowerShell 5.1
   controller checks passed. The pre-rename DLL remains the artifact covered by
   the recorded live session; the renamed DLL was not live-retested.

## How the packet-capture offsets were recovered

### Starting point and division of work

You supplied the initial retarget and rebuilt DLL: the relocated send,
service, event-check, and packet-destroy targets and their instruction
fingerprints. The starting hypotheses were not guessed from captured payloads.
They came from the earlier 5.59 Windows disassembly, which had identified
ENet-style packet ownership and event delivery by following the client update
loop and application send/receive paths.

I then checked those candidates independently against the 5.62 instructions,
the surviving build configuration, and the recorded session. This section
reconstructs that evidence trail from the retained files; it is not a claim
that every underlying ENet function was rediscovered from scratch.

### Finding functions, then reading offsets

An instruction fingerprint is a short sequence of bytes representing a
function's distinctive prologue or body. I searched for the previously saved
fingerprints in the new build. A single match suggested the corresponding
function had moved while retaining its code. It did **not**, by itself, prove
the arguments, structure layout, or runtime behavior. I then disassembled the
matched routine and its nearby callers and callees.

For every layout field, the evidence is an instruction that writes it during
construction or reads it during a known operation—not its position in a C++
struct. Structure offsets below are relative to the object start; body offsets
are relative to the report body, which is different.

| Item | 5.62 evidence and interpretation |
| --- | --- |
| `Packet` | Packet-create at `0x1412fb4b0` requests `0x30` bytes and initializes six fields. That established 48-byte allocation and the candidate offsets: refcount `+0x00`, flags `+0x08`, data `+0x10`, length `+0x18`, free callback `+0x20`, user data `+0x28`. On x64, the four bytes after the 32-bit flags are alignment padding. |
| Packet field meanings | Peer-send at `0x1412fc720` reads refcount `+0x00`, flags `+0x08`, and length `+0x18`. Packet-destroy at `0x1412fb560` reads callback `+0x20`, flags `+0x08`, and data `+0x10`. This cross-check distinguished a data pointer from inline payload bytes and showed why the logger reads 48 header bytes before following the data pointer. |
| `Event` | Host service `0x1412fcd10` and event-check `0x1412fccc0` clear the type, peer, and packet fields. Event dispatch `0x1412fd740` populates type `+0x00`, peer `+0x08`, event data `+0x14`, and packet `+0x18`. Peer-receive `0x1412fc2d0` writes the channel through event `+0x10`. Together these established a 32-byte event with type `+0x00`, peer `+0x08`, channel `+0x10`, data `+0x14`, and packet `+0x18`. |
| Selected `Peer` fields | Host-connect `0x1412fad70` copies the eight-byte address record to peer `+0x24` and writes connect ID at `+0x1c`. The first four address bytes are the recorded IPv4 value; the port is a host-order 16-bit value at `+0x28`. Peer-send's state and channel-count accesses corroborated `+0x38` and `+0x48`. These are selected offsets, not a claim to have recovered the entire peer structure. |

The resulting definitions are in `tools/packet-capture/capture_abi.h`. The original
`Packet559`/`Event559` names became `Packet562`/`Event562` during the artifact
rename; the layouts themselves did not change.

The logger's use follows directly from those instructions. On TX, the send
boundary supplies the packet object. On RX, the service/event boundary supplies
an event, whose packet pointer leads to the packet object. `packet_info()`
copies the 48-byte packet header, reads `length` and `data`, then copies that
many bytes from the separate payload allocation. It records application type
from the first little-endian four payload bytes when present. It does not infer
payload length from the packet allocation size. Peer metadata is read only
from the separately established address/connect-ID offsets.

This also explains why matching only the send address would have been
insufficient: with the wrong `data` or `length` offset, a hook could activate
successfully while copying invalid memory or reporting corrupt lengths.

### What confirmed the interpretation

The fixture exercised construction, copying before destruction, and receive
events against the declared layouts. The subsequent 5.62 session retained 67
packets and five events, with zero invalid records or write errors, and showed
plausible endpoint/connect-ID triples. That corroborated the offsets at
runtime. It did not validate every field under every possible packet lifetime
or prove complete ENet/protocol coverage.

## How the integrity-report identification was recovered

### Name, call flow, and serialization

This was a separate evidence chain from the ENet layout work. Earlier 5.59
analysis found the enum-name constructor at `0x1400841b0`, which explicitly
associates `NET_GAME_PACKET_APP_INTEGRITY_FAIL` with value `0x19`. That is
stronger than finding the text string alone.

Analysis then followed the corresponding report constructors and their send
path. The constructor at `0x140b25cd0`, and equivalent `0x140b3db50`, showed a
56-byte body with subtype `0x19` at body `+0x00`, auxiliary value at `+0x08`,
reason at `+0x14`, and two vector values at `+0x18` and `+0x20`. The send
wrapper allocated body length plus five bytes, wrote outer application type 4
in the first four bytes, copied the body after that prefix, and passed the
result to the ENet sender. The additional byte beyond the four-byte prefix and
56-byte body was not explained by that pass.

For 5.62, the two report helpers were relocated using exact prologue matches
and checked instruction-by-instruction. The observed serialization and the
sender's packet-data access at `+0x10` remained consistent with the earlier
findings. Call-site analysis found 35 direct calls to the primary constructor.
A widened instruction window resolved their reason arguments, including one
register-supplied reason of 1. No direct reason-10 call was found; indirect
and protected paths remain outside that result.

### Separating identification from runtime behavior

The static chain establishes why the implementation labels type 4, subtype
`0x19`, and a 56-byte body as the recovered integrity-report family. It does
not establish what every reason means, whether a particular report executes,
or how a server responds. The separate error-49 comparison used a raw
RIP-relative string reference because the string was not initially defined
in the analysis database; that work did not reveal the old 2.994 reason-10
checksum path in the same location.

The capture fixture exercised the implementation's classification behavior.
In the recorded 5.62 session, no subtype-`0x19` packet appeared. Therefore
there is no live packet example proving the identification in that session
and no live observation of suppression. The evidence supports the recovered
format and the fixture behavior, not live report blocking, comprehensive
coverage, or a server-side consequence.

## Limits and provenance

- No live integrity-report packet was observed. The session validates RX/TX capture and Stop, not live suppression or the absence of other reporting paths.
- The retarget and validation were recorded in `826b10c`; the 5.62 label correction was recorded in `9111c6b`.
- See [current-build validation](../../docs/archive/5.59/5.59-exe/networking/current-build-validation.md) for the 5.62 evidence, [older 5.59 networking research](../../docs/archive/5.59/5.59-exe/networking/README.md) for the original layouts, and [integrity reporting research](../../docs/archive/5.59/5.59-exe/integrity/README.md) for the original report-identification chain.
