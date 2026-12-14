# Title asset format evidence (2.994)

The replacement reads the supplied assets without modifying or exporting them.
`client/src/assets.rs` implements the formats as data readers; it does not
execute the original client. All offsets below are file offsets, not C++ object
layout assumptions.

## Evidence ledger

| Finding | Windows authoritative reference | Android naming corroboration | Status |
|---|---|---|---|
| RTFONT header is 152 bytes; character range at 18/20; 32-byte glyph records; 6-byte kerning records; 8-byte color records followed by texture | `Growtopia.exe` `FUN_14005d15c` | `libgrowtopia.so` `RTFont::Load` `00839684` | Confirmed static correspondence |
| RTTXTR height/width at 8/12, pixel format at 16, original height/width at 20/24, alpha at 28, mip count at 32 | `Growtopia.exe` `FUN_140081998` | `libgrowtopia.so` `Surface::LoadRTTexture` `008506d8` | Confirmed static correspondence |
| 100-byte texture header; 24-byte mip header; mip height/width/byte size at 100/104/108; pixel data starts 124 | Same texture readers | Same | Confirmed static correspondence |
| Glyph x/y/width/height are shorts +0/+2/+4/+6; offsets +8/+10; advance +28, width fallback when advance is zero | Font records loaded verbatim by Windows reader | `RTFont::DrawScaled` `0083a120` | Record layout supported by original asset bytes and Android rendering; rendering correspondence requires Windows follow-up |
| Formats 5121 (unsigned-byte) and 20000000 (embedded JPEG or raw RGB) | `FUN_140081998` raw path and `FFD8` detection | `008506d8` | Confirmed static correspondence |
| Font textures use premultiplication in original OpenGL upload | `FUN_140081998` texture type 1 and alpha path | `008506d8` | Replacement keeps straight alpha for Bevy blending; renderer design choice |
| RTPACK payload starts 32; compressed size +8; inflated size +12; compression marker +16=1 | Original file bytes and successful bounded zlib decompression | Not required | Confirmed fixture observation; original decoder control flow not yet annotated |

Ghidra project: `GrowtopiaReversal-v2.994`. Every decompilation request explicitly
selected `Growtopia.exe` or `libgrowtopia.so`. Windows reader addresses were found
through string xrefs: `RTFONT` at `14032db2c` -> `14005d249` within
`FUN_14005d15c`; embedded image failure at `140330da0` -> `140081c1f` within
`FUN_140081998`. Xrefs were read from the configured local Ghidra bridge on
port 8089 because the dynamically discovered xref tool was unavailable in the
agent's tool map. REA was managed by the parent investigation; this worker did
not open or close a separate session.

## Fixture observations and coverage

Read-only scan of all 911 `.rttex` files under the original `gameFiles/Growtopia v2-994`
found 627 RGBA and 284 RGB textures, all unsigned-byte format 5121. No GPU
compressed texture decoder is required by that asset inventory; unsupported
formats return an explicit error.

All five supplied `.rtfont` files contain characters 32 through 510 (exclusive
upper boundary 511), 479 32-byte glyph records, 26 color records and no kerning
records. Every embedded texture begins at 15688 and every glyph rectangle fits
its atlas. Atlas sizes: regular 512x256; regular x2 and icon 512x512; big and
big x2 1024x1024. Big x2 line height is 80; the `A` record has rectangle
(414,536,52,53), offset (-1,15), advance 50.

Readers validate signatures, bounds, unpacked sizes, nonzero dimensions, mip
dimensions, first mip payload size and glyph atlas bounds. Inflation is limited
to 256 MiB. The runtime uses the first mip; original later mip records are not
reconstructed into a Bevy mip chain. JPEG support follows the original format
branch, but none of the supplied standalone texture files exercise that branch.
Static parsing and compilation do not establish visual equivalence; screen
comparison is tracked by the title implementation report. Original font color
records store bytes A,R,G,B (for example code `$`: 0,255,252,197); alpha is
replaced by draw opacity. RTTEX pixel rows use OpenGL's lower-left origin, and
sampling crops to the original dimensions after reversing the row convention.
