# Modern native cache27: bounded item-record decoding

This is read-only evidence from
`%LOCALAPPDATA%\Growtopia\cache\items.dat` inspected on16October2026.
The main modern offline catalog remains the project's metadata authority. This
native cache supplies separate wire/cache format and name-correspondence evidence.
No catalog was replaced, rewritten, adapted, or published.

|Field|Observed value|
|---|---|
|Version|27|
|Records|16434,IDs0 through16433 sequential|
|Bytes|5748732|
|SHA-256|`eff775961cc8d62fd7e523990a0ecbc9421d34fda210c32bf954b2383e31d921`|
|Native rotate/add hash|966734738|
|Recorded session's advertised item hash|966734738|

The native cache matches the accepted item hash in all four captured acceptance
callbacks. Subtype24 carries a separate constant1125432991; its native producer
and purpose remain unverified. Hash equality is protocol compatibility evidence,
not a cryptographic proof of identical historical bytes. The main offline catalog
version26,23617 records/hash3865452893 remains the separate metadata authority.

## Record boundary evidence

The existing modern v11..26 decoder reaches the v26 trailing byte of each record.
Two candidate v27 extensions were evaluated immediately after that byte:

1. Fixed two extra bytes: IDs0..16258 align,then expected ID16259 reads4162358
   at file offset5687374. This hypothesis fails before end of file.
2. A little-endian u16 length followed by that many uninterpreted bytes: every
   ID0..16433 aligns and the parser consumes exactly5748732 bytes,with no tail.

The first16258 records have empty extensions. Record16258,Immortal Swordfish
Sword,has one byte `36` (ASCII6),so a fixed-two-byte reader lands one byte too
soon on its next record. In total18 records have nonempty new extensions; all
18 contain the single byte `36`. Record16433,Immortal Puppy Leash Seed,also
has that suffix. Empty fields and this nonempty boundary discriminator establish
variable-length framing; the semantic meaning of that byte remains unknown.
It is retained as bytes,with no requirement that it be UTF-8 or an integer.

The cache's ID9640 label is **My First World Lock**,agreeing with the captured
native lock dialog. The separate main modern catalog labels the same ID
Legendary Golden Gem Lock. This supports keeping native dialog names and the
selected offline catalog labels distinct. The matching accepted hash additionally
supports using this cache for captured-session protocol replay.

Exact selected record ranges,v27 extension offsets,the failed candidate and
source hashes are in [modern559-cache-boundaries.json](modern559-cache-boundaries.json).
Reproduce with `python docs/archive/5.59/modern559-native-cache/modern559-inspect-cache.py`.
The script reuses the existing decoder's prefix logic in memory and emits only
selected metadata and nonempty extension offsets,not a raw catalog export.

## Rust implementation and verification

`ItemDatabase::parse_for_profile(bytes,ProtocolVersion::Modern559)` now accepts
versions1..27. The default `parse_network` wrapper retains its existing1..26
range. Version27 adds the u16-length byte sequence after the existing v26 byte;
its complete serialized prefix and payload remain in `ItemInfo.modern_extensions`.
Other version gates and sequential-ID,allocation,EOF/truncation checks remain.
No session,media gate or runtime code was changed by this work.

A synthetic two-record fixture has one empty v27 field and one field containing
`36 ff 00`,ensuring alignment and arbitrary-byte retention are exercised. Tests
reject every truncated prefix,an oversized field length,trailing bytes,legacy
profile version27,and unknown version28. An explicit ignored local-input test
parses all16434 real cache records,checks native hash966734738 and the selected
name/nonempty suffixes. No proprietary catalog bytes were added to tests.

A standalone Rust harness ran20 items/inventory/world tests,including the real
native-cache test and both complete captured modern maps;all20 passed. This
establishes parser boundaries for the supplied inputs,not native rendering or
live modern-server compatibility.
