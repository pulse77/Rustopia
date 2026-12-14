# Tiles, inventory, planting, harvesting, and dropped objects — captured 5.59 session

This report describes the retained modern-client traffic in session `20261014T225447848Z-pid24316`. It is evidence for these particular interactions, not proof of complete 5.59 behavior or compatibility with Windows 2.994. Source packets are unchanged. The capture ended on a statistics record, with five packets reported dropped; absence of a packet is therefore not evidence that the protocol never sends it.

All offsets below are **absolute application-packet byte offsets**, little endian. Sequences are the capture's global sequence numbers, including connection events. QPC frequency is 10,000,000. The complete sequence/QPC/elapsed/blob-offset/length index is [tiles-packet-index.md](tiles-packet-index.md); exact sanitized headers and tile extensions are [tiles-decoded.json](tiles-decoded.json). Reproduce both with `python docs/archive/5.59/5.59-packets/20261014T225447848Z-pid24316/tiles-decode.py`. The shared decoder validates source bounds and framing.

## Packet fields established by these exchanges

All binary requests/replies listed here are application type 4, with a 56-byte update header following the type's four bytes. No-extension packets occupy 61 captured bytes: four-byte type, 56-byte header, one trailing byte. Do not treat that last byte as a field or include it in extension parsing. Its exact value is retained separately in the evidence JSON.

|Absolute offset|Width/type|Observed use|
|---:|---|---|
|0|u32|Application type 4|
|4|u8|Update subtype: 3 tile action/change, 8 damage, 9 inventory snapshot, 10 clothing toggle, 11 collect request, 12 tree change, 13 inventory delta, 14 object change; 5 serialized tile replacement|
|5|u8|Spawned Lava Seed has 4; other object spawns in this trace have 0. Meaning of 4 is unresolved.|
|6/7|u8/u8|Delta13 removal/addition quantities; seed placement reply7 contains fruit count 2 in this trace|
|8|i32|Sender/actor net ID: client requests0; server updates3 in first world,1 in later world; object spawn uses -1|
|12|i32|Object spawn provenance -1 for breaking/harvest,3 for player drop; collected-object replies -1. Tree-removal reply -1. Do not conflate with net ID.|
|16|u32|Flags:0 ordinarily;0x10 on wrench actions and last punch;0x08 means extension present|
|20|f32|Object spawn quantity:1.0; zero for object collection reply|
|24|i32/u32|Overloaded value: selected item ID, damage amount6, object UID on collect, item ID on spawn/delta|
|28/32|f32/f32|Action's player position or spawned object's position|
|36/40/44|f32 each|Zero throughout the non-movement tile/object records indexed here|
|48/52|i32/i32|Tile target for action/change; collection request48 instead holds position checksum,52 zero|
|56|u32|Extension byte length;0 normally|
|60|bytes|Extension begins here when flags include0x08|

The subtype labels are supported by direction, requests, matching coordinates/item IDs, server text, and serialized tile bytes. Existing 2.994 source was used to suggest field interpretations, then compared with this capture. It does not establish modern-client internal layouts or every flag's meaning.

## Inventory snapshot and observed changes

RX30 has subtype9, flags8, extension length67. Its extension is `01` (version/opaque byte), capacity `10 00 00 00` =16, **u16** stack count `0f 00` =15, then15 four-byte records `u16 item ID, u8 amount, u8 flags`. The declared67 bytes are exactly `7+15*4`; the trailing framing byte is outside the extension. This is a concrete format difference from the repository's older 2.994 parser, which currently uses a one-byte stack count.

|ID|Name from modern offline catalog|Initial amount|Flags|
|---:|---|---:|---:|
|18|Fist|1|0|
|32|Wrench|1|0|
|2|Dirt|133|0|
|3|Dirt Seed|3|0|
|337|Stone Wall Seed|1|0|
|15|Cave Background Seed|4|0|
|11|Rock Seed|7|0|
|14|Cave Background|44|0|
|4|Lava|54|0|
|10|Rock|42|0|
|5|Lava Seed|3|0|
|101|Wood Block Seed|13|0|
|5028|Earth Essence|1|0|
|370|Cargo Shorts|4|1|
|223|Wooden Table Seed|1|0|

Catalog labels were decoded directly from `GrowtopiaServer\GrowtopiaGame\items.dat`, version26,23617 records,SHA-256 `8002e037237735170ebc0d5b6210d8e4904cf9f460006db38d9494b570cdce3c`, using the existing `docs/research/block-breaking-research/decode_modern_items.py`. These labels do not prove that the native client loaded that exact file. Packet IDs and server descriptions are the primary evidence here.

Only three explicit subtype13 deltas were captured:

|Seq|Removal byte6|Addition byte7|Item ID24|Trigger|
|---:|---:|---:|---:|---|
|268|1|0|15|Splicing Cave Background Seed into an existing Lava Seed tree|
|298|1|0|5028|Confirmed trash dialog|
|306|1|0|223|Confirmed drop dialog|

Ordinary placement and collection use their corresponding change/object replies in this trace; no separate subtype13 accompanies them. Deducting one placed item and crediting a collected object is the existing 2.994 client's model, strongly consistent with these exchanges, but no later inventory snapshot verifies all modern resulting totals. The captured clothing transaction below independently associates item370 with the initially equipped Cargo Shorts; the inventory flag byte was not refreshed afterward, so its modern transition is not directly observed.

## Clothing toggle: removing Cargo Shorts

Initial RX87 `OnSetClothing` for local actor3 has VariantList index1 vec3 `[0,0,370]`; indices2/3 are zero vec3, index4 u32 `2190853119` (`0x8295c3ff`),index5 vec3 `[0,0,0]`. Item370 is also the initial inventory's only stack with flag1.

TX276 (QPC `9117798614572`,blob offset98596,length61,elapsed32.3743407s) is application4/subtype10,item370 at offset24,every other header field zero. The subsequent authoritative RX283 (QPC `9117809153675`,offset99070,length143,elapsed33.428251s) calls `OnSetClothing` for actor3. Index1 becomes `[0,0,0]`,indices2/3 remain zero,index4 remains2190853119,and index5 changes to `[0,1,0]`. Its update header additionally carries data100 at24 and extension length82. RX282 just before it updates role skins/icons.

This is an observed removal of the initially equipped item370 after the subtype10 request. It supports calling subtype10 an equipment toggle, but the reverse operation (equipping an absent item) is not captured. No subtype13 inventory quantity change accompanies it; the item's initial stack amount4 is not a count of equipped copies. The coordinate meanings of the clothing vec3 slots and special index5 values require separate recovery. Exact callbacks are retained in [tiles-clothing-and-balance.json](tiles-clothing-and-balance.json).

## Placing blocks

The client sends type4/subtype3 with selected item ID24, its pixel position28/32 and target tile coordinates48/52. The server's successful reply is subtype3 with the same item/position/tile and actor3 (later1), rather than the request's actor0. All rows below have flags0.

|TX→RX sequence|Item|Tile|Position|Observed result|
|---|---|---|---|---|
|124→126|2 Dirt|(55,22)|(1729,706)|Accepted placement|
|128→130|2 Dirt|(55,21)|(1729,706)|Accepted placement|
|165→167|4 Lava|(55,22)|(1707,642)|Accepted placement|
|169→172|4 Lava|(55,21)|(1707,642)|Accepted placement|
|171→174|4 Lava|(55,20)|(1707,642)|Accepted placement|
|176→178|4 Lava|(54,19)|(1707,642)|Accepted placement|
|869→871|10 Rock|(68,22)|(2112,738)|Accepted placement in later world; actor1|

These requests contain no explicit inventory quantity, item name, or world name. The current world supplies the target context. The same subtype3 with value18 is used for punching and final tile destruction, so direction and surrounding damage/replies matter.

## Punching and breaking

A punch request is subtype3, selected item18 (Fist), player position and targeted tile. Server subtype8 returns damage value6 at offset24, not item ID6. A completed ordinary break is subtype3/value18 at the same tile. Existing 2.994 behavior interprets this action-zero item as clearing the current foreground (or background when foreground is absent). In this trace, the sequence and subsequent placements corroborate clearing; the capture alone does not expose the exact client damage accumulator or animation timing.

|Target and previously placed item|TX punch sequences|RX damage8 sequences|RX final change3|Observations|
|---|---|---|---:|---|
|(55,21),Dirt2|138,141,144,147|140,143|149|4 requests;2 captured damage updates;break|
|(55,22),Dirt2|152,155,158|154,157|160|3 requests;2 damage updates;break|
|(54,19),Lava4|181,184,187,190,193,195|183,189,192|196|6 requests;3 damage updates;break|
|(55,20),Lava4|201,204,207,210|203,206,209|212|4 requests;3 damage updates;break|
|(55,21),Lava4|215,218,221,224,227|217,220,223|230|5 requests;3 damage updates;Lava Seed spawn229 before final change230|
|(55,22),Lava4|231,234,237,240|233,236,239|242|4 requests;3 damage updates;break|
|(64,25),preexisting tile in later world|874|876|None captured|Flags0x10 on both;damage6 only|

A held punch can produce another request while an earlier reply is in flight. Do not assume a bijection between every TX punch and every RX damage. The damage6 encoding agrees with offline Dirt break_hits18 and Lava break_hits24 (three/four increments respectively), but several groups contain extra requests without captured incremental replies; neither dropped packets nor throttling can be isolated from this record. TX spacing often approximates0.204s, with the first repeats in some groups about0.187s; that is capture timing, not proof of an engine-wide fixed attack period.

No Dirt block/seed drops appear in the retained two Dirt-break groups. The six ordinary final-change replies include only one observed spawned drop, Lava Seed5, seq229. This is not a proof of drop probabilities.

## Collecting, planting, and splicing a seed

RX229 spawns item5 Lava Seed at(1760,677),quantity1.0,net ID-1,word12=-1,byte5=4. Subsequent TX248 requests subtype11/value1,position(1754,648),checksum2406 at48 and0 at52. `1754+648+4=2406`. RX250 console says one Lava Seed collected; RX251 subtype14/net ID3/word12-1/value1 acknowledges removal of UID1. No subtype13 addition is captured.

TX255 then plants Lava Seed5 at(57,22),position(1778,738). RX257 replies subtype3 with item5 and the same tile,byte6=0,byte7=2; this is the only subtype3 reply with a nonzero byte7. Server callbacks258/259 identify the planted item as Lava. Existing tree interpretation maps byte7 to fruit count, but this log cannot establish what visual fruit distribution corresponds to2.

TX264 sends item15 Cave Background Seed to **the same occupied tile**. Server replies266 says the two seeds spliced into a Lava Rock Tree; RX268 removes one item15 from inventory. RX269 is subtype5 at(57,22),extension14 bytes:

`7d 01 00 00 00 00 15 00 04 00 00 00 00 04`

The serialized tile reads foreground381 (Lava Rock Seed),background0,parent0,flags0x0015,extra type4 (tree),elapsed age0 u32,fruit count4 u8. No subtype3/item15 acceptance is present; the replacement tile and inventory delta describe this transformation. Related callbacks270–273 record Lava Rock planting/discovery. This is evidence for this one seed pairing, not a general splicing recipe table.

## Manual inventory trash and drop

TX293 text requests `action|trash` with itemID5028. The server's dialog294 supplies dialog name `trash_item`,itemID5028,and count input. TX297 returns `action|dialog_return`, `dialog_name|trash_item`, `itemID|5028|`, `count|01`. RX298 removes1 at byte6,ID5028 at24; RX299 confirms one Earth Essence trashed. There is no object spawn for this deletion.

TX301 text requests `action|drop`,itemID223. Dialog302 supplies `drop_item`; TX305 returns that dialog,itemID223,count1. RX306 removes1 from inventory; RX307 subtype14 spawns Wooden Table Seed223,amount1.0,position(1950,707),actor-1,word12=3. Word12 distinguishes this player-originated drop from the break/harvest spawns (-1). No collection request/reply for this seed is retained later.

See [dialogs-and-locks.md](dialogs-and-locks.md) for the broader text/dialog convention. This report's binary evidence retains the removal and object spawn, not authentication or unrelated private callback text.

## Harvesting and collecting a block plus a gem

TX390 sends Fist18 to(48,25),position(1471,738). This differs from the ordinary multi-hit break groups:

|Seq|Direction/subtype|Content|
|---:|---|---|
|392|RX14|Spawn Sign20,quantity1.0,position(1548,814),actor-1,word12-1,byte5=0|
|393|RX14|Spawn Gems112,quantity1.0,position(1541,815),actor-1,word12-1,byte5=0|
|394|RX12|Tree change at(48,25),actor3,word12=-1,value0,zero position|
|401|TX11|Collect UID4 at player position(1523,802),checksum2329=(1523+802+4)|
|402|TX11|Collect UID3 at player position(1532,802),checksum2338=(1532+802+4)|
|403|RX14|Remove UID4,actor3,word12-1,zero quantity and position|
|407|RX14|Remove UID3,actor3,word12-1,zero quantity and position|

The existing tree protocol treats word12=-1 in subtype12 as harvested tree removal. Drop item IDs and that tree-specific reply support harvest rather than destruction of a placed Sign block. The initial map73 contains foreground21 (Sign Seed) at(48,25),tile flags0x0015,extra type4,age231 and fruit count1 (extension offset20462). This independently establishes that the Sign drop came from a Sign tree. Damage subtype8 does not appear in this group.

Object IDs are not sent explicitly in the actor-1 spawn packets. The sequential UID model infers1 for Lava Seed229,2 for manually dropped Wooden Table Seed307,3 for Sign392,and4 for Gem393. Requests/replies identify1,3,4 explicitly. Corroboration: RX250 says Lava Seed collected and RX406 says one Sign collected. No adjacent `OnSetBux` or inventory subtype13 is present for the gem; later `OnSetBux` callbacks exist but their timing does not establish direct causality for this pickup. Initial31/65 carry VariantList index1 tag10 eight-byte integer24; later504/794 carry25. Signedness is unestablished; these nonnegative values decode identically either way. This is consistent with a one-gem balance increase, but no adjacent callback fixes the exact update time. The initial map has candidate zero object-count/UID words in its modern suffix, but that suffix is not fully decoded; the object-counter origin remains unverified. The spawn packet alone cannot distinguish an inferred counter from another client allocation mechanism.

Pickup requests carry integer pixel positions represented as f32 and checksum`trunc(x)+trunc(y)+4` in the field normally used for tile_x; all three examples here are already integral. These three samples establish the observed sum; they do not test rounding for fractional/negative coordinates or overflow. The object position differs from the moving player's pickup position. No exact pickup collision radius or animation-completion condition can be recovered solely from these packets.

## Serialized tile updates related to wrench dialogs

Tile edits arrive as subtype5 with complete per-tile extensions. Sign text update323 targets(58,22),flags8,extension44:foreground20,background0,parent0,tile flags0x0011,extra type2,u16 text length29,UTF-8 text `hello world this is a sign!!!`,then i32-1. The sent text and dialog round trip belong in the dialogs report. There is no subtype13 cost for changing its text.

Lock updates372/373 target(45,22) with identical26-byte extensions. Foreground9640 has the label Legendary Golden Gem Lock in the modern offline catalog, **while the native server dialog names the captured lock My First World Lock**. Preserve this discrepancy: the packet ID is9640, native dialog text is authoritative for this interaction, and the separate catalog is only a supporting label source. It does not establish the native metadata identity. The serialized fields are background52,parent0,tile flags0x0081,extra type3. Updates385/386 use the same fields and extra bytes but tile flags0x0001. The changed bit0x80 agrees with changing the lock's Public checkbox on then off: dialogs and server console explicitly identify PUBLIC versus PRIVATE build/break permission. This is not lock destruction, ownership release, or removal of the lock. Every other byte in these four extensions is unchanged. Duplicate updates are genuinely present at different capture offsets/QPCs; do not deduplicate before recording the evidence. No inference is made here about the meanings of unparsed lock-owner/access bytes or full ownership rules.

## Acceptance boundaries

Observed: exact wire fields, the listed accepted placements/destructions, damage6 replies, inventory snapshot/deltas, Cargo Shorts removal, explicit trash/drop transactions, one seed collection, one seed planting/splice, tree harvest, block/gem pickup acknowledgments, sign text update and lock flag change. The logged modern traffic is the authority for these transactions.

Still unestablished: native damage/attack timing logic, drop RNG probabilities, pickup collision bounds, all inventory totals after changes, allocation/counter origin until map corroboration, arbitrary tile-extra decoding, seed/tree growth over time, full lock permission rules, and unseen interactions. These findings can inform a modern-client implementation but must not silently replace 2.994 layouts or packet handlers.
