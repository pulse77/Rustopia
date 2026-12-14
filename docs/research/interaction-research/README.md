# Windows 2.994 ordinary interactions

Static investigation on 2026-10-10 using the existing Ghidra project `GrowtopiaReversal-v2.994`. Explicit program `/WindowsGame/gameFiles/Growtopia v2-994/Growtopia.exe` used for every Windows call; Android discovery program `/com.rtsoft.growtopia_2.994.apk/lib/arm64-v8a/libgrowtopia.so`. No original runtime, debugger, live-memory access, or packet capture. REA skill applied; the existing Ghidra MCP and schema-advertised read-only xrefs returned the evidence. No REA dossier or native runtime parity is claimed.

All header offsets below are relative to the 56-byte update, after the four-byte application envelope. Raw Ghidra results remain in `evidence/`, including decompiler warnings and unresolved argument recovery. Prior dispatch evidence was copied into `windows-dispatch.c`. Four verified bookmarks under `Growtopia2.994-Interactions` were saved on the Windows program (inventory reader, outgoing interaction, pickup activation, object mutation).

## Inventory

High static confidence: dispatch `1401a66b8` subtype9 calls reader `140289590`. Extension: u8 opaque/version, u32 capacity, u8 stack count, then that many `(i16 item ID, u8 amount, u8 flags)` records. Each record is four bytes; count is unsigned. The native reader skips invalid/zero IDs and zero quantities, filters illegal items, forces IDs18/32 to quantity1, and uses flags&1 for equipped clothing. It does not clamp snapshot quantity to item max. Selected item is reset to18 after reading.

Subtype13 uses item ID at+0x14. Byte2 nonzero removes that amount; otherwise byte3 adds that amount. `140289e74` clamps removal to available, erases empty stack, ignores gems112, and has no permanent-tool exception. `140289cac` ignores gems112, caps addition against item max-stack byte at Windows ItemInfo+0xe2, and handles max0/add1 as quantity1. New stack insertion rejects existing stack count>249. Exact checked framing, positive IDs and duplicate rejection in Rust are defensive differences, not recovered native behavior.

## Tile changes and outgoing interaction

High static confidence: subtype3 calls `14029a1c4` -> `14029f630` with tile x/y at+0x2c/+0x30 and item ID+0x14. Layer selection uses the item's **action type**, not item ID: action0 clears foreground when present, otherwise background. Thus inbound18 (fist, action0) can remove a block. Types18,22,23,28 set background through `14028e164`; ordinary other nonzero types set foreground through `14028db88`. Type19 seed has a special empty-foreground branch. Native foreground removal deletes tile extra and updates collision/autotile state; generic extra/seed/machine behavior is outside the ordinary loop.

Subtype8 is tile damage/tree state, not dropped-object change: `14029a1c4` calls `14028fcd8` with damage+0x14 at tile+0x2c/+0x30, plus a type36 extra branch. Dropped-object changes are subtype14. Confirmed foreground clear masks bits4,0x40,0x80,0x200 and extra bit1; background clear masks0x100. Both setters reset damage. Placement debits one item only for local actor, nonzero item action, max-stack nonzero (`140272c24` tests max-stack==0), and header float+0x28==0. Native inventory debit happens on acknowledgement; later independent deltas must not be assumed redundant without inspecting server behavior.

`1401a9668` builds outgoing reliable subtype3: zero all56 bytes, item+0x14, local avatar pixel x/y+0x18/+0x1c, target tile x/y+0x2c/+0x30, flags+0x0c bit0x10 when facing left. Net ID remains0 in the builder. Keyboard punch `1402429a0` sends item18 and scans horizontal avatar offsets32/64 pixels, stopping before96. Cursor interaction `1401bb140` expands the local collision rectangle on all four sides by range and checks selected tile membership. Punch getter `1401aa994` is `(GameLogic+0x22c modifier +2)*32`; build getter `1401aa8f4` uses modifier+0x230. This is rectangle-based reach, not a Euclidean-radius claim.

`140244a88` reloads the encoded punch countdown at avatar+0x150. Initializer bytes at`1400035f8` load float literal`140337d28` (`cd cc 4c 3e` =0.2 seconds), then initialize scalar`14040b8e8`. This establishes base reload only; gear, held-input, animation and special-use cadence remain partially traced. A rewrite without predicted map/inventory edits is a bounded implementation choice; it does not reproduce every native visual prediction.

## Objects and pickup

High static confidence: subtype14 -> `14029a1c4` -> `14029e7bc`. Actor/netID+4 ==-1 spawns: item+0x14, quantity from int(float+0x10), position+0x18/+0x1c, flags byte1. `14029e22c` increments the world's last object UID; the header does not carry spawn UID. Actor==-3 replaces existing object's fields, locating UID at+8. Other actors remove the object UID at+0x14. Dispatch awards the old object's item/amount when actor equals local netID; gems112 update separate gem counters, other items use native AddItem. Keep unknown/missing UID errors explicit in the rewrite.

Android `GameLogicComponent::OnActivateObject`0098f530 guided Windows match`1401a9bfc`; Windows collect.wav xref at`14034af48` independently identifies the function. It checks unattempted object timestamp, local avatar, object center tile collision/display-box access, equipment restrictions and CanFitItem. It stamps the object pending before sending and adds movement flag0x4000. Outgoing pickup zeroes56 bytes, subtype11, object UID+0x14, local pixel position+0x18/+0x1c, and `trunc(x)+trunc(y)+4` at+0x2c; reliable transport.

Windows auto-pickup`14024f6d0` checks strict avatar/object rectangle overlap and scale effect==1.0, then calls activation. Object rectangle`14029df5c` is `[x,y,x+16,y+16]`. Android named ProcessMapObjectsWeAreTouching00a97484 corroborates role and overlap order without transferring ABI offsets.

## Limits

Recovered ordinary snapshot/delta, block placement/removal, object spawn/update/remove and request fields are sufficient for bounded synthetic/private-fixture implementation. Unresolved: all item-specific interactions/extras, equipment-dependent reach/cadence, full pickup eligibility, damage/crack timing, server ordering, packet captures and original-runtime comparison. Static evidence does not establish that a supplied server's independent inventory/delta/object notifications cannot double count; its notification sequence must be inspected during fixture validation.
