# Windows 2.994 world loading

Static investigation, 2026-10-09. This pass did not launch the original client or inspect live memory. Windows is authoritative; the supplied private server corroborates only its limited TEST fixture. `client/src/world.rs` implements a checked network reader from these findings.

The existing Ghidra instance reports project `GrowtopiaReversal-v2.994`, Windows program `/WindowsGame/gameFiles/Growtopia v2-994/Growtopia.exe`, and Android arm64 `/com.rtsoft.growtopia_2.994.apk/lib/arm64-v8a/libgrowtopia.so`. All calls used explicit program paths. REA skill was read; direct existing Ghidra tools supplied this evidence. No REA dossier was claimed. A verified WorldLoading bookmark was saved at Windows `140299d74`.

## Reader contract

Outer application message 4 contains the 56-byte update header. Update subtype 4 in `1401a66b8` calls `140299d74` with extension data and **network=true**. The extension begins at outer byte60. Existing envelope evidence is in `server-connection-research.md`.

Little-endian world extension, in exact order:

| Field | Serialized representation | Windows evidence |
|---|---|---|
| format version | u16; latest supported native version11 | `140299d74` |
| world flags/field | u32; precise semantics unresolved | `140299d74` |
| name | u16 byte length, bytes | `140093cbc` |
| width, height, tile count | three u32 | `14029ee6c` |
| tiles | count variable-length records | `14028e2cc` |
| dropped-object count, last UID | two u32 | `14029e5bc` |
| dropped objects | count records, 16 bytes each | `14029de44` |
| environment footer, version>2 | four u16, one u32; meanings unresolved | `140299d74` |

Each tile starts with four u16: foreground ID, background ID, parent field, flags. **flags&2 consumes an additional u16 parent field**, replacing the first one. **flags&1 consumes a u8 tile-extra type followed by its type-specific body**. Tile memory occupies128 bytes on Windows; that is not its wire stride. The native count ceiling branch rejects count>=65026; checked reconstruction additionally requires positive dimensions and count=width*height, enforces lengths before allocation, and rejects unsupported format versions instead of following the native warning-and-continue behavior.

Native tile load compares item IDs with the loaded item database, replacing invalid IDs with0. Reconstruction instead rejects invalid IDs so incompatible item/world fixtures are observable. Native object load replaces invalid object item ID with2; reconstruction rejects it. These are explicit error-handling differences.

`14029404c` is the extra serializer. Door extra **type1 in network=true mode is str16 label then u8 flags**. Offline/save mode serializes three strings before that byte. Do not confuse these modes. This is why the supplied fixture's `1, str16("EXIT"), 0` parses correctly. The recovered parser supports additional simple branches as opaque complete bodies, and rejects unimplemented extras rather than guessing their lengths. Item-specific, offline, and complex extra branches remain incomplete; raw decompilation is retained for future expansion.

Dropped objects are u16 item ID, two f32 position values, u8 quantity, u8 flags, u32 UID. The two floats are recovered as a raw8-byte transfer by Windows and corroborated by fixture serialization. Finite-coordinate checks and object count<=300000 are reconstruction safety checks. Footer values remain opaque and preserved; they have not been renamed to invented weather semantics.

## Spawn and map transition

The map branch prepares game entities, hides the console overlay, establishes map state, calls the network reader, rebuilds graphics, processes optional skin/role-skin sends, and sets a later deadline6500ms after current app time. There is **no unconditional map acknowledgement** in this branch. Final helper `1400a6eb4` can conditionally send type3 `action|chaching\r\n`; its preceding flag/helper conditions are not fully recovered and it is not required by the fixture.

OnSpawn registration in existing `evidence/server-connection/accept-1401a33a4.c` maps to `1401ac03c`. It requires an existing world and reads spawn/type, posXY, netID/userID, name, country, invis, mstate, smstate, colrect. `spawn|avatar` builds the avatar; `type|local` selects local controllers and writes the local player pointer. posXY values are copied directly into entity position fields at Windows offsets8/c, without multiplying by tile size. The fixture's1600|768 is therefore a pixel position. Full avatar appearance/controller behavior remains outside this world-loading pass.

Windows has `action|quit_to_exit` strings at `14034b308` and `14035b900`; fixture session.hpp handles that action by returning to the world selector. Those strings alone do not prove every native exit button callback. Network/world state should be replaced only following server world/menu messages.

## Focused background follow-up

Windows post-map `1402a95e8` calls `14029b208` then `1402aa5c4`. The getter chooses world u16 at offset0x90, falling back to offset0x8c when zero. These correspond to environment footer `fields[2]` and `fields[0]`. `1402aa5c4` uses this value as background ID. ID0/default constructs `14012cee8`, whose vtable is explicitly `Background_Default::vftable`. The constructor loads `game/sun.rttex`, `game/hills3.rttex`, `game/hills2.rttex`, `game/hills1.rttex`, and `game/cloud.rttex`. Thus the fixture's zero footer chooses the native layered default background; a plain sky is only an approximation. No parallax equations or layer positioning were recovered in this bounded follow-up.

World renderer constructor `1402a7238` initializes its embedded camera through `1402a6bd0`, whose vtable is explicitly WorldCamera. That constructor clears slots and sets two floats to1.0. Constructor values do not establish initial camera tracking, bounds, or scaling after spawn. Base tile/autotile mapping remains unresolved. Raw successful setup/constructor evidence is in `evidence/world-render-setup.json`, `world-background-link.json`, and `world-render-constructors.json`.

## Fixture and remaining gaps

`GrowtopiaServer/server/protocol.hpp::test_world` and `gameplay.hpp::World::serialize` emit version3 TEST,100x60,6000 tiles: main door at50,24 with type1 EXIT extra, bedrock at50,25 and bottom row, dirt starting row25, cave background14 starting row25. Objects reflect current in-memory fixture drops. `session.hpp` sends subtype4, then inventory/spawn according to join-stage. This server does not implement validate_world; world-validation timeout behavior must therefore be checked separately.

Raw Windows pseudocode is preserved in `evidence/world-header.json`, `world-readers.json`, `world-tiles.json`, `world-extras.json`, `world-dispatch.json`, `world-spawn.json`. Android `World::LoadFromMem` at0094836c has the same reader order/latest-version gate and supports the Windows match, while differing memory offsets are not transferred. Android DrawTile00a61d10 was requested as a discovery probe but did not return decompilation within timeout; no tile adjacency/camera/rendering-parity conclusion follows from it. Basic texture_x/y32px rendering remains provisional. Runtime parity, all extra types, environment meaning, tile adjacency/autotiling, animation, camera, and avatar rendering remain unresolved.
