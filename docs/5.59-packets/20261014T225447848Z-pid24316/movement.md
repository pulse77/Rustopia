# Modern 5.59 movement, jumping and respawn packets

Analysis date: 2026-10-15. Source: the retained application packets in
`%LOCALAPPDATA%\GrowtopiaRewrite\analysis\5.59-packets\20261014T225447848Z-pid24316`.
These are observations of the modern client, not evidence of Windows 2.994
compatibility. No reference client was launched for this analysis.

## Evidence and limits

All 215 retained application-type-4/subtype-0 packets are outgoing: 205 on
connection 3 and 10 on connection 5. There is no incoming subtype-0 movement
packet in this retained capture. This establishes the outgoing format used by
the recorded local player, not the format/behavior of other players' movement
or the absence of server corrections in other sessions.

The capture's last record is `stats`, not `stop`; it reports five dropped
records, zero invalid records and zero write errors. Retained byte ranges and
record sequence numbers are contiguous, but this is an incomplete observation.
Absence of a retained message cannot prove that it never occurred.

References `#N` below mean the logger's `sequence`, not line number. Blob offsets
are byte offsets into `packets.bin`. Time is `(qpc - 9117474871165) / 10000000`,
relative to the first captured event, not the first packet. The QPC frequency
is 10,000,000 ticks/second. Arrival/send-hook timing is not frame timing or
end-to-end network latency.

- [movement-state.csv](movement-state.csv) contains every retained subtype-0
  packet, including exact QPC, blob offset, transport metadata and decoded fields.
- [movement-callbacks.json](movement-callbacks.json) contains selected positioning,
  death/freeze, camera and positioned-audio callbacks without account identities.
- [movement-evidence.py](movement-evidence.py) regenerates these scoped extracts.
  The independent [analyze.py](analyze.py) decoder corroborated the respawn records.

The Rust `title-client/src/avatar.rs` and `network/wire.rs` readers supplied
candidate field names/layouts. Those files document 2.994 research. Here the
modern bytes independently establish numeric values and framing; semantic names
such as velocity, grounded and facing are explicitly assessed below rather than
transferring every old interpretation.

## Exact outgoing movement envelope

Every retained movement packet is 61 bytes, on channel 0. The first four bytes
are little-endian `u32(4)`; byte 4 is subtype `0`. There is a 56-byte update
header at packet offsets 4..59 and one extra byte at offset 60. All integer and
float fields below are little-endian, with floats decoded as IEEE-754 `f32`.

| Application offset | Header offset | Width/type | Observed field/value |
|---|---|---|---|
| 0 | — | u32 | application type 4 |
| 4 | 0 | u8 | subtype 0 |
| 5, 6, 7 | 1, 2, 3 | three u8 | all zero |
| 8 | 4 | i32 | net-ID field: zero in all outgoing movement |
| 12 | 8 | i32 | zero |
| 16 | 12 | u32 | state/action bitmask, detailed below |
| 20 | 16 | f32 | zero |
| 24 | 20 | i32 | zero except nine placement-associated records, which carry item IDs |
| 28 | 24 | f32 | X position |
| 32 | 28 | f32 | Y position |
| 36 | 32 | f32 | X velocity candidate |
| 40 | 36 | f32 | Y velocity candidate |
| 44 | 40 | f32 | zero |
| 48 | 44 | i32 | action tile X, otherwise -1 |
| 52 | 48 | i32 | action tile Y, otherwise -1 |
| 56 | 52 | u32 | extension length: zero |
| 60 | — | u8 | captured extra byte, varies |

The net-ID field being zero is consequential: local movement does not put the
server's avatar net-ID there, although incoming callbacks address net-ID 3 on
connection 3 and net-ID 1 on connection 5. The server can associate outgoing
movement with the sending peer. This does not establish the server's internal
association algorithm.

All retained X/Y values are integral-valued floats. Velocity values can be
fractional, including `20.400390625`, `229.599609375`, `244.8046875` and
`-122.40234375`. Positions cannot be treated as an integer wire type, and their
integer-valued samples do not prove the internal simulation lacks subpixel state.
Movement right increases X; upward portions decrease Y.

The extra byte is `00` in 191 records, `65` in 22, `20` in one and `60` in one.
It is outside the zero-length extension. Do not require a NUL trailer or interpret
this byte as a movement field. Its allocation/initialization cause is unknown
from these packets.

Transport `packet_flags` is 0 in 175 movement records and 1 in 40. This is distinct
from the application state bitmask at offset 16. Ordinary motion and all thirteen
jump-associated bit-0x80 records use transport flags 0; spawn/death/respawn markers
use flags 1, and flags 1 also occurs on unchanged idle state. A rewrite which
sends every movement update identically misses this observed transport variation.

## Running, stopping and falling

Movement is sent as periodic state snapshots, not explicit text commands named
`run`, `left`, `right` or `jump`. The following uninterrupted retained sequence
shows moving right, dropping to a lower surface, jumping and coming to rest.
Position/velocity values are taken directly from the binary fields; displayed
velocity decimals are shortened here, with exact values in the CSV.

| Sequence | Seconds | Blob offset | Flags | X,Y | VX,VY |
|---|---:|---:|---|---|---|
| 111 | 9.0739179 | 87715 | 0x20 | 1440,738 | 20.4004,0 |
| 112 | 9.2762921 | 87776 | 0x20 | 1471,738 | 250,0 |
| 113 | 9.4801006 | 87837 | 0x00 | 1484,758 | 0,187 |
| 114 | 9.6842753 | 87898 | 0x20 | 1485,802 | 40.8008,0 |
| 115 | 9.8888497 | 87959 | 0x20 | 1520,802 | 229.5996,0 |
| 116 | 10.0921152 | 88020 | 0x80 | 1569,767 | 250,-382 |
| 117 | 10.2960935 | 88081 | 0x00 | 1618,711 | 250,-178 |
| 118 | 10.5002937 | 88142 | 0x00 | 1667,701 | 250,111 |
| 119 | 10.7044874 | 88203 | 0x20 | 1705,706 | 86.7969,0 |
| 120 | 10.9084042 | 88264 | 0x20 | 1707,706 | 0,0 |

The observed horizontal values range from -250 to +250. Sustained leftward
travel appears in #419..438; #419 and #420 report -250, then several snapshots
report about -229.6 while X moves roughly 49 pixels per 204 ms. The snapshots
are consistent with a capped velocity and acceleration/deceleration, but they
do not uniquely determine the integrator or prove those values are universal
limits under equipment/status effects.

The `0x10` bit is strongly consistent with facing left: it remains set when
stopped after leftward movement, and ordinary rightward motion generally clears
it. It is not simply `VX < 0`: #340 has flags `0x10`, positive VX
`20.400390625`, X=1587, Y=658. An orientation state can outlive/reverse relative
to instantaneous velocity. The raw input state was not recorded.

The `0x20` bit is strongly consistent with grounded state: observed stationary
surfaces and horizontal travel at constant Y usually have it; upward/downward
samples usually clear it. At #329 the position is already Y=706 but VY remains
400 and flags are `0x10`; #330 is still Y=706, VY=0 and flags `0x30`. A coordinate
matching a surface is insufficient to derive grounded state for that snapshot.

## Jumping

Thirteen retained snapshots carry bit `0x80`: #116, #133, #281, #325, #331,
#334, #344, #410, #414, #417, #423, #429 and #459. They are `0x80` when the
facing-like bit is clear and `0x90` when it is set. This is a jump-associated
event marker, inferred from surrounding arcs and upward velocities. It is not a
continuous airborne flag: #117 is still ascending without it, and #331 has it
with positive VY=77. The latter can represent an event whose physics already
changed by sampling time; the packet alone cannot identify the exact cause.

A leftward arc is retained as:

| Sequence | Seconds | Blob offset | Flags | X,Y | VX,VY |
|---|---:|---:|---|---|---|
| 325 | 67.6180897 | 105446 | 0x90 | 1867,691 | -250,-433 |
| 326 | 67.8220150 | 105507 | 0x10 | 1818,625 | -250,-229 |
| 327 | 68.0265509 | 105568 | 0x10 | 1769,601 | -250,-25 |
| 328 | 68.2300313 | 105629 | 0x10 | 1731,634 | -86.7969,264 |
| 329 | 68.4340187 | 105690 | 0x10 | 1729,706 | 0,400 |
| 330 | 68.6380327 | 105751 | 0x30 | 1710,706 | -204.0039,0 |

The strongest sampled initial jump value is VY=-450 in #334. Several ascending
sample pairs increase VY by 204 over about 204 ms, consistent with acceleration
around +1000 units/s². Other pairs increase by 289, and some arcs end earlier.
The largest sampled downward velocity is 400. These are observations and useful
physics hypotheses, not proof of exact gravity, jump impulse, release behavior,
ceiling collision, terminal velocity or simulation timestep. Packet intervals
are much larger than game frames, and no keyboard/button timeline is present.
There is no retained standalone jump-request packet which precedes each arc.

## Send cadence and idle state

Among consecutive movement records on the same connection, 179 intervals are
between 190 and 230 ms; their median is 203.9962 ms. Most round to 204 ms. This
supports approximately five snapshots/second during active movement. It does
not prove an exact 200 ms internal timer: scheduling/frame quantization is not
captured, and action-driven updates interrupt the cadence.

Action-associated state can be sent sooner: for example #168 to #170 is
approximately 102 ms and #175 to #177 approximately 68 ms. Their flags
carry placement state rather than ordinary motion.

Long stationary periods show repeated unchanged states. In #353..389 the player
remains X=1471,Y=738,VX=VY=0,flags=0x30. Movement records come in pairs separated
by about 204 ms, then a gap of about 1.802 seconds before the next pair: #353
at 74.724 s, #354 at 74.928 s, #358 at 76.730 s, #359 at 76.934 s. This is an
observed idle resend pattern near a two-second period, not byte-identical
suppression of all idle state. Other gaps are much longer (#292 to #314 is
24.097 s); UI state, send policy and five capture drops are not disentangled.

## Spawn and server position placement

At world entry on connection 3, incoming #82 is `OnSetPos(vec2(1440,736))`,
net-ID 3, delay field 0, QPC 9117509761031, blob offset 77518. Outgoing #103
at 3.4894299 s sends position 1440,736, velocity 0,17, flags `0x04`, transport
flags 1. #105 at 3.7160445 s sends position 1440,738, velocity 0,0, flags
`0x24`, transport flags 1. Later records use ordinary `0x20`.

The second playable-world entry repeats this shape on connection 5: #852
`OnSetPos(vec2(2112,736))`, net-ID 1, QPC 9119018781719, offset 250868;
#864 at 154.3911982 s sends 2112,736, velocity 0,17, flags `0x04`; #865
at 154.5371999 s sends 2112,738, velocity 0,0, flags `0x24`. Both outgoing
records use transport flags 1. Bit `0x04` is associated with spawn/position
reset, but its exact acknowledgement/teleport semantics require client-code
evidence. The two-pixel settling is observed, not proof of sprite origin or
collision-box size.

## Manual respawn: complete retained chain

Only one explicit `action|respawn` request is retained. It is application type 2,
not type 3; #441 has channel 0, transport flags 1, length 20, QPC 9118493164802,
blob offset 119331. Its entire application body is the 15 bytes
`action|respawn\n` followed by extra byte `0x1e`. The extra byte is not a clean
NUL; an implementation should preserve the distinction between the action
line and the captured trailer instead of declaring `respawn\n\x1e` an action
name.

All following callbacks use application type 4/subtype 1, header flags `0x08`,
net-ID 3, channel 0 and transport flags 1. The extension is an indexed VariantList;
slot 0 is the callback name as string/tag 2.

| Sequence | Direction | Seconds | QPC | Blob offset | Bytes | Message / header delay |
|---|---|---:|---:|---:|---:|---|
| 441 | TX | 101.8293637 | 9118493164802 | 119331 | 20 | type 2: `action\|respawn\n` + 1e |
| 442 | RX | 101.9991565 | 9118494862730 | 119351 | 90 | `OnSetFreezeState`, slot 1 u32/tag 5 = 2; delay 0 |
| 443 | RX | 101.9991920 | 9118494863085 | 119441 | 76 | `OnKilled`, no argument; delay 0 |
| 444 | RX | 101.9991974 | 9118494863139 | 119517 | 86 | `OnSetPos`, slot 1 vec2/tag 3 = [1440,736]; delay 2000 |
| 445 | RX | 101.9992024 | 9118494863189 | 119603 | 108 | `OnPlayPositioned`, slot 1 string/tag 2 = `audio/teleport.wav`; delay 2020 |
| 446 | TX | 102.0160540 | 9118495031705 | 119711 | 61 | state 0x934, position [563,578], velocity [0,0], transport flags 1 |
| 447 | TX | 102.2203312 | 9118497074477 | 119772 | 61 | state 0x30, same position/velocity, transport flags 0 |
| 448 | TX | 102.4243386 | 9118499114551 | 119833 | 61 | state 0x30, same position/velocity, transport flags 1 |
| 449 | TX | 104.0125967 | 9118514997132 | 119894 | 61 | state 0x2814, position [1440,736], velocity [0,17], transport flags 1 |
| 450 | TX | 104.2090668 | 9118516961833 | 119955 | 61 | state 0x30, position [1440,738], velocity [0,0], transport flags 0 |
| 451 | TX | 104.4132248 | 9118519003413 | 120016 | 61 | state 0x30, same position/velocity, transport flags 1 |

The first response arrives 169.7928 ms after the send hook. All four callbacks
arrive within 45.9 microseconds of each other. Therefore the 2000/2020 values
are not server delays before transmission: the server delivers the delayed
position/audio callbacks immediately. The outgoing position reset appears
2.0133993 seconds after #444, consistent with the client scheduling the
position callback by its header delay in milliseconds. This corroborates the
delay interpretation for this sequence; callback dispatch code and rendering
were not observed directly. The audio packet is logged, but audible playback
and its exact execution time are not measured here.

`0x934 = 0x800 | 0x100 | 0x20 | 0x10 | 0x04` occurs immediately after death;
`0x2814 = 0x2000 | 0x800 | 0x10 | 0x04` accompanies the eventual reset.
The isolated `0x100` and `0x2000` bits are death/respawn-associated observations,
not verified definitions. Both packets have item/data zero and tile [-1,-1],
so bit `0x800` is not by itself a sufficient predicate for a block interaction.
No automatic hazard-death or spike-specific respawn request is retained.

## All observed state-mask combinations

| Mask | Count | Evidence/interpretation |
|---|---:|---|
| 0x00 | 12 | ordinary airborne/right-facing-like snapshots |
| 0x04 | 2 | first state after entry positioning: #103, #864 |
| 0x10 | 22 | facing-left-like, commonly airborne |
| 0x20 | 61 | grounded-like, facing-right-like |
| 0x24 | 2 | entry positioning then settling: #105, #865 |
| 0x30 | 51 | grounded-like plus facing-left-like |
| 0x80 | 5 | jump-associated pulse |
| 0x90 | 8 | jump-associated pulse plus facing-left-like |
| 0x934 | 1 | death-associated state, #446 |
| 0xa20 | 38 | punch/break-associated state, action tile present |
| 0xa30 | 1 | punch/break-associated state plus facing-left-like, #875 |
| 0xc20 | 9 | placement-associated state, nonzero item/data and action tile |
| 0x2814 | 1 | respawn reset, #449 |
| 0x4000 | 1 | #249, [1773,664], velocity [127.598,204] |
| 0x4020 | 1 | #404, [1560,802], velocity [250,0] |

The two `0x4000` occurrences correlate with movement near collection sequences,
but the bit's exact meaning is unresolved here. See the interaction report for
the associated object packets; coincidence cannot establish a pickup flag.
Punch/placement details belong in the interaction report. This movement stream
also communicates action/animation state: it must not be documented solely as
a four-float position/velocity packet.

## Implementation implications and remaining acceptance gaps

The capture establishes a modern wire recipe: send type 4/subtype 0 state with
position, velocity, independent orientation/grounded-like bits, action pulses,
zero outgoing net-ID, [-1,-1] inactive action coordinates, and the observed
transport choices. Respawn is a type-2 text action followed by a server callback
batch with delayed position/audio dispatch, then client state resets.

It does not establish the full movement simulator, equipment modifiers,
collision rules, other-player interpolation, reliable/unreliable resend policy,
the meaning of every bit, visual death timing or server anti-cheat validation.
There is no measured input timeline or matched frame recording. Future runtime
tests should capture input edges and frame/state timing alongside packets before
claiming exact physics or frame parity. These modern observations should be
versioned separately before any transfer into the reconstruction targeting 2.994.
