# Server parity: world and tile gameplay rules

Status: first complete pass. Sections 1.4 and 3 come from disassembly and carry
more **[U]** labels than the rest; sections 4-9 were read by delegated passes
over the same export and merged here (spot-checked, not line-by-line re-verified).

Source: static reading of the Ghidra export of a historical Linux game-server
binary with symbols (`references/server-binaries/ghidra_srv/out_server/`,
`by_class/*.c`, `decomp.c`, `functions.tsv`) and its `config.txt` /
`item_definitions.txt` (`references/server-binaries/SomeSandboxGameBinary/`).
Nothing was executed. The reference speaks an OLD protocol
(`RT_SERVER_PROTOCOL` checks around 0x1f/32): rules and server decisions are
recorded here, byte layouts are not authoritative for 5.63.

Labels: **[C]** confirmed in decompiled code, **[U]** uncertain / inferred.
Addresses are function entry points in the reference binary.

Known export gap: `GameWorld::HandleTileChangeRequest @005afa70` (30 785 bytes,
the punch/place dispatcher) and `GameWorld::OnUseConsumableItem @005bf910`
failed to decompile in the export and again in a headless retry
("Overriding symbol with different type size"). Rules that live only inside
them are recovered from disassembly and are labelled accordingly.

## 0. Helpers and layouts used below

- `Random(n)` @0049e530 = `rand() % n` (0 when n==0). **[C]**
- `RandomRange(a,b)` @0049e550 = `a + rand() % (b-a)` (b exclusive; a when a==b). **[C]**
- `RandomRangeFloat(a,b)` @0049e580 = `a + rand()*(1/2^31)*(b-a)`. **[C]**
- `GiveOrTake(a,n)` @0049e5d0 = `a + rand() % (2n) - n`. **[C]**
- `GetOffsetForRandomItemPlacement` @00586ea0 = `(x = GiveOrTake(0,12), y = GiveOrTake(0,8))` pixels. **[C]**
- `ItemInfo` (0x140 bytes): +0 id, +4 action type, +0x34 collision type,
  +0x40 hits-to-destroy (u8, "health"), +0x42 flags u16 (0x01 flippable,
  0x02 editable, 0x04 seedless, 0x08 permanent, 0x10 dropless, 0x80 world
  lock; high byte 0x4000 holiday), +0x48 damage reset seconds, +0x64 max tiles
  to lock (`set_lock_power`; the seed parser stores `max_fruit` in the same
  slot, default 5), +0x5c/+0x5e splice ingredient seed ids, +0x60 seconds to
  bloom (default `TimeToGrow`; providers: minutes*60), +0x68 grow multiplier
  (u8), +0x6c rarity (u16; ingredient rarities summed, cap 999), +0x6e max
  stack, +0xb8 two 12-byte extra-drop records
  `{u8 min, u8 max, u16 item, f32 chancePercent, u8 flags}`. **[C]**
- `Tile` (0x50 bytes): +0 fg, +2 bg, +4 flags u16 (0x08 tree drops seed,
  0x10, 0x20 flipped, 0x40 switched on/open, 0x80 public lock, 0x100 bg
  toggle), +0x28 `TileExtra*`, +0x30 damage (u8), +0x34 damage expiry tick
  (ms), +0x3c parent lock tile index (0 = none). **[C]**
- `World`: +0xd0 pointer to the world-lock tile (null = no world lock). **[C]**

## 1. Punch damage and breaking

### 1.1 Damage bookkeeping: `Tile::ApplyDamage(int dmg)` @0078dfc0 **[C]**

1. If fg == 718 (0x2ce) the damage is forced to 1.
2. If `tile.damageExpiry < GetTick()` then damage and expiry reset to 0
   (remember `wasDamaged = old damage` only when not expired).
3. The item that takes damage is fg if non-zero, else bg
   (`Tile::GetItemIDThatWillTakeDamage` @0078dfa0).
4. `damage = min(item.hitsToDestroy, damage + dmg)`.
5. `damageExpiry = GetTick() + item.resetSeconds * 1000`.
6. Punch side effects on the fg item (flag 0x40 = open/on is XOR-toggled):
   - action 12 (switchable): no toggle for id 1908 (0x774); ids 3616 (0xe20)
     and 4884 (0x1314) only toggle on the first hit of a fresh damage cycle
     (`damage - dmg <= 0`) and, while Faction Wars runs, flip a separate
     byte instead; id 4992 (0x1380) toggles only when the tile had no
     unexpired damage; everything else toggles every hit.
   - id 3768 (0xeb8) toggles every hit regardless of action.
   - actions 31, 32, 39 and 45 (45 except ids 3772/0xebc and 4712/0x1268)
     toggle every hit unless `IsAdventureItem(id)`.
7. Background side effects: bg action 23 toggles tile flag 0x100 every hit;
   bg action 22 with collision type 5 clears 0x100 if set.

`Tile::GetHealthPercent` @0078e1f0 = `1 - damage / hitsToDestroy`, with the
same expiry reset. `Tile::IsBreakable` @0078dc70: action 13 and 15 are
unbreakable (main door, bedrock). `ItemInfo::IsEditable` @00773940 = flag 0x02.

### 1.2 Target protection: `GameWorld::ValidateTileLocation` @00586ba0 **[C]**

For non-super-mods: fg 3760 (0xeb0) and fg 8 (bedrock) can never be targeted;
on fg 6 (main door) only items 4844..4848 (0x12ec..0x12f0) may be used.
Super-mods bypass.

### 1.3 Edit permission **[C]**

`Tile::PlayerHasAccessToEdit(userID, world)` @0078f890:
- tile is itself a lock (`extra.type == 3`): `HasKeyToLock(extra, user, tile)`;
- else controlling lock = parent tile (+0x3c) if non-zero, else the world
  lock (`World+0xd0`); none -> allowed;
- `TileExtra::HasKeyToLock` @00797930: true if the lock tile has flag 0x80
  (public), or user == owner (+0xc), or user is in the access vector.
- `PlayerHasAccessToEditNoLock` @0078f940: same but a lock tile itself ignores
  its public flag. `PlayerIsActualOwner` @0078f9e0: owner id equality only
  (true when no lock controls the tile).
- `Tile::IsAPubliclyLockedArea` @0078f830: parent lock has 0x80, or world lock
  has 0x80.

### 1.4 Dispatcher `GameWorld::HandleTileChangeRequest(client, pkt, update)` @005afa70

Recovered from disassembly (call order, string references, immediates), not
from pseudocode. Packet fields: item id at update+0x14 (18 = fist), tile x/y at
+0x2c/+0x30, claimed player position at +0x18/+0x1c.

Pre-checks, in order **[C]** unless marked:
1. Dead player -> ignore. If trading -> `TradeManager::AbortTradeWithMessage`
   ("<name> is too busy to trade!").
2. `TimeSinceLastTrade() <= 4999 ms` -> private bubble
   "`5[`2Wait a few seconds!``]``", reject.
3. World state (`GameWorld+0x264`) == 1 -> ignore.
4. `GameClient::CanPunchAgain` @00518db0: rejects while `GetTick() <=
   client.nextPunchTick` and answers with a type 0x15 packet (ping/ack).
   Related config: `max_punches_per_minute|300`,
   `punches_per_minute_to_ban|400`. **[U]** how nextPunchTick is advanced.
5. Fist -> `ResetLastPunchTimeToNow`; other items -> `ResetLastItemUseTimeToNow`.
6. Item flag 0x0400 (mod-only item) used by a non-mod -> hack log
   "%s tried to use moditem %d (%s)." and reject.
7. `GetTileSafe(x,y)` null -> "invalid tile at %d,%d". Tile at the claimed
   player position null -> "%s on illegal tile at %.2f %.2f".
8. Burning tile (tile flag 0x1000): only items 822, 3064, 4844, 4846, 4848
   pass; anything else just gets `HandlePingRequest` (no change).
9. A* reachability (`punch_astar_active|1`): `StraightLine_AStar(playerTile,
   targetTile)`; failures beyond `punch_astar_fail_dist_to_log` are hack-logged
   ("%s can't reach tile he claims to be punching from ...").
10. Distance: `GameClient::GetDistToTileInTiles` @00519220 =
    `int(|playerTilePos - targetTilePos| / 32)` must be `<= 10`
    (`GameServer+0xc0`, default 10 = `max_distance_to_use_tile|10`), else
    reject + hack log. Skipped for items 4284, 3704 and 4844..4848.
11. For non-mods in a normal state: claimed position must be within 260 px
    (`GameServer+0x14c` default 260.0 = `max_punch_pixels_before_ban|260`) of
    the target tile centre (measured from claimed `(x, y - 16)`), then the
    range box test: player box `(x, y)-(x+20, y+30)` grown on every side by
    `R * 32` px must overlap the tile rect. `R = GetMaxPunchRangeTiles()`
    @00516e40 for the fist and `GetMaxBuildRangeTiles()` @00516e30 otherwise;
    both are an obfuscated per-client byte minus 126 set from item/play-mod
    stats. **[U]** default values (client-side defaults are punch 2 / build
    2..3 tiles; not read here).
12. `ValidateTileLocation` (1.2).
13. Placement only: `GetPlayersInRect(tileRect)`; if a player other than the
    placer stands in the tile the request is rejected (exception: items
    4844..4848). **[U]** exact branch polarity; the placer standing there is
    handled by a separate branch.
14. Target is a lock tile and the actor is not allowed: private bubble
    "That area is owned by `w<display name>" + `audio/punch_locked.wav`.

Punch path (item 18) **[C]** call order:
- `GameClient::OnPunched`, extra-stat counter, trade abort
  ("Canceling trade because `w<name>`` started attacking stuff.").
- Controlling lock present and actor is not a ghost-mod:
  `TileExtra::HasKeyToLock(lockExtra, userID, lockTile)` must pass, else
  `audio/punch_locked.wav` is broadcast positioned and nothing happens.
  Punching a lock you do not own -> `OnPunchedSomeoneElsesLock` (section 6).
- Dialog/feature tiles are diverted before damage (each only when
  `GetHealthPercent()==1`, i.e. first hit): mannequin, action 90 (lobster
  trap), id 3448, dress-up, 1790, 1900, 2398, 4228, 4654, 4210, 4238, 4264,
  4222 (NPC/vendor style dialogs), mailbox ("There are `5N`` letter(s) in the
  mailbox."), achievement block, bulletin etc.
- Ready tree (`GetFruitBloomProgressPercent() >= 1`): `GainXP(rarity/5 + 1)`
  when rarity <= 998, achievement event 2, `OnPunchedTreeWithFruit`
  (section 4) and stop. Ready provider: `GainXP(1)`,
  `OnPunchedProviderWithFruit`, then normal damage continues.
- World lock (ids 242, 1796, 2408, 2950, 4428, 4802, 5260 per `IsWorldLock`
  @007756e0): refused with "Can't smash the World Lock while Untradeable
  blocks exist!" when any tile with the untradeable item flag remains.
- Item flag 0x0200 (auto-pickup): `PlayerItems::HaveRoomForItem` must be true
  else bubble "I better not break that, I have no room to pick it up!".
- Owner-only breaks: untradeable flag 0x8000 -> "Only the world owner can
  break Untradeable blocks!"; action 63 -> "Only the world owner can mess with
  fishies!"; id 2946 -> "Only the block's owner can break it!"; VIP entrance
  -> "Only the owner can smash a VIP Entrance!". Container guards: "Empty the
  machine before smashing!", "Empty the Display Shelf before smashing!",
  "Empty the box before breaking it!", "Empty the fish tank before smashing!",
  "Remove the prizes before smashing!", "Empty the <name> before smashing!".
- Damage per hit = `GameClient::GetPunchDamage()` @00518640 =
  `max(0, int(6.0 + client.punchDamageMod))` (mod float at client+0x398, 0 by
  default). Item 1618 takes double; battle worlds use
  `int(dmg * Battle::BlockDamageModifier() + 0.5)`.
- `Tile::ApplyDamage(dmg)` then `ApplyEffectAfterPunchingTile`.
- If `GetHealthPercent() > 0`: broadcast packet type 8 (tile damage) with the
  damage amount in the int field; weather machines (actions 41, 81, 89) toggle
  the world weather to their `ItemInfo+0x7c` weather id on the first hit;
  jammers print their on/off console lines ("Signal jammer enabled. This world
  is now `4hidden`` from the universe.", "`2Antigravity enabled!``" ...).
- If health reaches 0: `SpawnObjectFromDestroyedTile` (section 2), achievement
  event, then XP: when the item is not permanent (flag 0x08) and rarity != 999
  and it was not a tree: `GainXP(rarity / 5 + 1)`; quest progress type 2 (+1)
  and type 3 (+rarity). Then the tile is cleared through
  `World::HandlePacketTileChangeRequest` (type 3, item 18) and broadcast.
  World lock removal broadcasts "`5[```w<world>`` has had its `$World Lock``
  removed!`5]``", clears the DB owner, resets VIP doors, achievement blocks
  and the world category; checkpoints call `CheckpointDestroyed`.

`GameClientPlayerProfile::GetXPNeeded` @00720360 = `50 * level^2 + 100`. **[C]**

## 2. Break rewards

### 2.1 `GameWorld::SpawnObjectFromDestroyedTile(tile, client)` @0059d7e0 **[C]**

Order of decisions for the destroyed item (fg, else bg):
1. Tree -> `SpawnItemsOnDestroyedTree` (section 4) and stop.
2. fg 610 (0x262) -> `BreakBunnyEgg`, effect 0x43, stop.
3. Both extra-drop records of the item (skip when record flag bit0 set):
   if `RandomRangeFloat(0,100) < chancePercent` drop
   `RandomRange(min, max+1)` of the record item (holiday-flagged items only
   when `HolidaySpliceCheck`; item 2222 capped by a global "reindeer"
   counter < 1500).
4. Wearing item 3144 (0xc48) in body slot 6: `Random(1000)==0` drops 1x 2034.
5. If item flag 0x08 (permanent) is NOT set:
   - action 5 (treasure-like): id 2478 -> `LockesMysteryBox()` item; id 3604
     -> `TreasureHoard()` (112 means `RandomRange(50,200)` gems); id 3608 ->
     `Random(4)+1` of item 3610; otherwise `Random(rarity)+1` gems.
   - action 90 with tile flag 0x40 -> 1x item 3936.
   - ids 3402 / 392 -> `Shatter_Heartstone`.
   - otherwise `OnItemKilledSpawnItemsOnTile(item, tile, lucky)` with
     `lucky = LuckyEffectTriggered(client)`, then `DropEssenceAndDayBlock`.
     When the world lock is an Emerald Lock (2408): `Random(20)==0` adds 1 gem.
6. If item flag 0x08 (permanent) IS set: the item itself is always dropped
   (1x, offset `(GiveOrTake(0,12), GiveOrTake(0,8))`, not merged) and its
   object id is returned. A mod breaking a lock (action 3) without access is
   written to the notes DB.

### 2.2 `OnBlockSmashSpawnThings(item, lucky, &block, &seed, &gems)` @008adee0 **[C]**

```
block = seed = false; gems = 0
if Random(3) == 0 or lucky:
    if !(flags & 0x10 dropless): block = true
    if !lucky:
        if Random(4) == 0: return            # block only (1/12 overall), no gems
        if !(flags & 0x04 seedless): seed = true
        block = false; return                # seed only (3/12 overall), no gems
    if Random(4) == 0 and !(flags & 0x04): seed = true   # lucky: block + maybe seed
if rarity == 999 or (flags & 0x04): return
if Random(20) == 0 or lucky: gems = 1
q = rarity >> 2
bonus = 0
if q > 1:
    if rarity < 31: q = (q * 3) >> 2
    gems += Random(q)
    if RandomRangeFloat(0,100) < extra_gem_mul_chance:        # config, default 0
        bonus = min(100, Random(int(gems * extra_gem_mul)))    # config, default 0
gems = bonus + gems * (lucky ? 5 : 1)
```

So without luck: 2/3 of breaks give gems only, 1/12 the block, 1/4 the seed
(seed item id = block id + 1 via `ItemInfoManager::GetBaseItem(id+1)`).
`LuckyEffectTriggered` @008ae0a0: play-mod type 0x19 active and
`Random(10)==0`, or holiday 4 and `Random(15)==0`.

### 2.3 `GameWorld::OnItemKilledSpawnItemsOnTile` @0059d2b0 **[C]**

Applies 2.2, then: play-mod 0xb4 gives `Random(10)==0` -> +1 gem; item-effect
mod 0x12 > 0 adds an extra seed; mod 0x14 > 0 adds an extra block; play-mod
0xa7 with gems>0 and `Random(10)==0` doubles gems; item-effect mod 0x10 adds
`int(mod)` gems. Block/seed objects spawn at `(GiveOrTake(0,12),
GiveOrTake(0,8))` from the tile centre; gems through `SpawnGemsOnTile`.

### 2.4 Gems: `GameWorld::SpawnGemsOnTile(tile, amount, owner)` @0059c5b0 **[C]**

Gem item id 112. Denominations `g_gemInfo = {1,5,10,50,100}`
(`OneTimePacketInit` @00722a50). The amount is split greedily, largest first,
into one object per denomination unit, each at a fresh random offset; when the
app "consolidate" flag (`App+0x13c`) is set, `ConsolidateGemsAtTile`
@0059bfd0 merges with gem objects already centred on the tile instead.

### 2.5 `GameWorld::DropEssenceAndDayBlock` @0059b6a0 **[C]** (protocol >= 32 only)

Chance `(35 * min(rarity,100)) / 100000` per break (beta-item servers: +100000,
i.e. always). Weighted pick: day-of-week block `5032 + 2*(unixDay % 7)` weight
17500 (17375 plus item `5286 + 2*(day%7)` weight 125 during one hard-coded
week), essence by item "+0xc" class {0:5028, 1:5024, 2:5030, 3:5026} weight
7500, Riding Chicken 5018 weight 1.

## 3. Placement rules

From the same dispatcher (place path, entry ~005b473a) **[C]** call order,
**[U]** where a condition was not fully traced:
- Target fg must be empty for a foreground item (else
  `audio/cant_place_tile.wav` to the placer), except seeds (action 19 -> 
  `OnTryingToUseASeedOnSomething`), locks (action 3 ->
  `OnTryingToUseALockOnSomething`), consumables (action 8/56-style ->
  `OnUseConsumableItem`) and display/donation targets (`OnDropItemOn...`).
- The actor must hold the item (`GetCountOfAnItem > 0`) unless
  `ItemInfo::IsUnlimited`. One item is removed (`PlayerItems::RemoveItem`).
- Edit access through the controlling lock as in 1.3; special lock type
  4994 (0x1382, builder-style lock): "This lock allows breaking only!" when the
  actor is not the owner/admin.
- World-lock-only items (item flag 0x80): need a world lock ("This item can
  only be used in World-Locked worlds!") and cannot go into public areas
  ("This item can't be placed in areas designated as public!").
- Untradeable items (flag 0x8000): "Only the world's owner can place
  Untradeable items.".
- Items 226, 1276/1278, 3616, 3750, 4758, 4992, 4884 and weather machines
  (actions 41/81/89) inside a locked area need real access
  (`HasActualKeyToLock`): "This item can't be used by strangers in locked
  areas that are marked public.".
- One-per-world items with their messages: Signal Jammer 226, Punch Jammer
  1276, Zombie Jammer 1278, Ghost Charm 3750, Mini-Mod 4758, Antigravity
  Generator 4992, Balloon Jammer 4884, Guardian Pineapple 3616, Firehouse
  3072, Xenonite Crystal 2072 ("This world already has a `$<Name>`` somewhere
  on it, ..."); Security Camera 1436 max 8 ("This world already has 8
  `$Security Cameras``, that's the limit!"); heart monitors capped
  ("``Due to wiring concerns, you can only place N Heart Monitors in a
  world."); generic "``You can only have one <name> in a world.".
- VIP Entrance: only the world owner may place it.
- Level gate: "You need to be at least `9Level 10`` or a `9Supporter`` to use
  this!" for one item family. **[U]** which.
- Background vs foreground: actions 18, 22, 23 and 28 write the background
  layer (see `World::HandlePacketTileChangeRequest` @0073c800); everything else
  writes the foreground. Placing a collidable item (action 31/32/39 doors and
  platforms included) calls `World::OnSolidObjectAdded`, and
  `ScatterItemsOnTile` @0058a2e0 pushes dropped objects out of the tile.
- Flip: packet flag bit 0x10 sets tile flag 0x20 (faces left).
- After placement: providers start with growth `RandomRange(0, 60 *
  item.providerMinutes)`; doors show a tutorial tip; password doors get the
  label "Password Door"; `[R] %s placed %s in %s` is logged for tracked items.
- Main door 6, bedrock 8 and item 3760 can never be replaced or punched
  (1.2). Punching the background happens only when fg is empty
  (`GetItemIDThatWillTakeDamage`).

## 4. Trees and seeds

Grow time **[C]**: `TimeToGrow(item)` @008ae100 = `rarity == 999 ? 3600 :
rarity^3 + 30*rarity` seconds; it is only the default for `ItemInfo+0x60`
(`seconds_to_bloom`). Growth is stored as accumulated seconds
(`TileExtra+0x2c`) plus last-fold tick (`+0x28`); `TileExtra::GetGrowth`
@00796290 adds elapsed wall time. `Tile::GetFruitBloomProgressPercent` @0078f550
= `min(1, growth / growTime)`; ready at 1.0. Offline growth: on world load
`World::ArtificallyAge(secondsSinceLastSave)` -> `Tile::ArtificallyAge`
@0078f6a0 -> `ModGrowth(+secs, max = growTime)` for trees and providers. There
is no per-tick tree update.

Planting (`GameWorld::OnTryingToUseASeedOnSomething` @005a5400, item action 19,
seed id = block id + 1) **[C]**:
1. Target is neither a tree nor empty fg (nor 610): bubble "You can only use
   seeds on blank tiles or existing trees.".
2. `WorldTileMap::CanTreeGrowHere` @00741830: tile (x, y+1) must exist and be
   collidable, else "Can't plant a tree in the air!" (also checked for splices).
3. `GetTreeSpawnInfo(seed)` @008ade10:
   - fruit count = `max(1, RandomRange(1, max_fruit))` -> 1..max_fruit-1
     (1..4 with the default 5); seeds 1791, 2866, 2916 always 1; seeds 1787,
     1789, 4455 give 0;
   - "will drop a seed" (tile flag 0x08) = not seedless and
     `Random((rarity >> 2) + 3) == 0`.
4. Tile gets a type-4 extra with growth 0, flag 0x10 set, flag 0x08 per roll,
   fruit count in the extra; one seed removed; the type-3 packet is broadcast
   with fruit count and seed flag in its header bytes.
5. Head starts via `ModGrowth(add, max = growTime)`: a full solar collector in
   the world gives +growTime/4 (and is drained); play-mod 0xb0 gives
   +growTime/20; item-effect mod 0xc = p% gives +growTime/(100/p) with bubble
   "Accelerated tree growth!". Quest progress type 4 (+rarity). No XP.

Splicing (same function + `Tile::SpliceTree` @0078f5e0) **[C]**:
- Reject when tile flag 0x04 (already spliced): "It would be too dangerous to
  try to mix three seeds."; when bloom >= 1: "This tree is already too big to
  splice another seed with.".
- Recipe: `ItemInfoManager::GetItemFromMix(a, b)` @00774230 scans seed items
  for `{seed1, seed2}` (`+0x5c/+0x5e`, from `setup_seed` in
  `item_definitions.txt`) matching the pair in either order; first match wins.
  No recipe: "Hmm, it looks like `w<A>`` and `w<B>`` can't be spliced.".
- Holiday-flagged results need `HolidaySpliceCheck` @005f0640.
- Success: fg = result seed, flag 0x04 set, growth reset to 0, fruit count and
  seed flag re-rolled with `GetTreeSpawnInfo(result)`, one seed consumed, same
  head starts, full tile update broadcast, bubble "`w<A>`` and `w<B>`` have
  been spliced to make a `$<Tree name>``!" + `audio/success.wav`. No XP.

Harvest (`GameWorld::OnPunchedTreeWithFruit` @005a83b0; one punch on a ready
tree) **[C]**:
- XP before the call: `GainXP(rarity / 5 + 1)` when rarity <= 998.
- fruit units = stored fruit count; Hand Scythe 1068 worn and rarity < 100:
  x2, and `RandomRange(0,100) < 70` breaks one scythe ("Your Hand Scythe
  broke!"); otherwise fuel-pack harvesters (hand 1830/1966 + fuel pack, 10 %)
  x2.
- Per unit: drop a stack of `RandomRange(1, growMultiplier)` (1 when the
  multiplier is 1) of `ChooseFruitForTree(seedId - 1)` at the standard random
  offset (random-grow families pick from hard-coded tables).
- Once per harvest (only if units > 0): gems = `GemsToSpawnOnTreeSmash`
  @008addd0 = rarity 999 ? 0 : `Random(max(q, 2))` with `q = rarity >> 2`,
  and `q = (q*3) >> 2` when rarity < 31.
- Extra-drop records of the block item (skip record flag bit1): chance
  `RandomRangeFloat(0,100) < chance`, count `RandomRange(min, max+1)`, bubbles
  "A `w<name>`` falls out!" / "<n> `w<name>s`` fall out!".
- Tile flag 0x08: drop one seed with bubble "A `w<Seed name>`` falls out!".
- The tree tile is removed with a type 0xc packet (growth field -1) broadcast
  to the world.
- Special trees 1787, 1789, 2035, 2037, 4455: no fruit/gems, always a seed.

Punching an unripe tree **[C]**: ordinary block damage against the seed item's
hits; on destruction `SpawnItemsOnDestroyedTree` @0059ba90: un-spliced tree
50 % (`Random(4) > 1`) returns its seed; spliced tree rolls 50 % independently
for each ingredient seed (x offsets -10 / +10).

Providers (extra type 9; `OnPunchedProviderWithFruit` @0059c9b0) **[C]**: ready
at bloom >= 1 (`setup_provider` minutes); punch gives `GainXP(1)` and
`RandomRange(min, max)` of the provider item (gems via `SpawnGemsOnTile`), then
growth resets to `RandomRange(0, headstartMinutes*60)` **[U]** and the tile is
re-broadcast. On placement growth starts at `RandomRange(0, minutes*60)`.

Sprays (`OnUseConsumableItem` @005bf910, disassembly) **[C]**:

| Item | Id | Growth added |
|---|---|---|
| Grow Spray Fertilizer | 228 | 3 600 s |
| Deluxe Grow Spray | 1778 | 86 400 s |
| Ultra Grow Spray | 1062 | 2 592 000 s |

Not a tree: "Tap on a growing tree to use this."; ready tree: "This tree has
already bloomed, don't waste your spray on it!". Effect:
`Tile::ArtificallyAge(seconds)` clamped at the grow time, full tile update,
`audio/spray.wav`, overlay "<Tree> grew to full size!" or "<Tree> aged
`$N`` hours/days".

## 5. Dropped objects

Recovered by a delegated read of the same export; spot-checked against
`SpawnGemsOnTile` and the dispatcher.

Object record (`WorldObject::Serialize` @007cc590): pos x,y floats (top-left),
item u16, count u8, flags u8, objectID u32. Box is 16x16
(`WorldObject::GetWorldRect` @007cc550); the centre `pos+8` decides the tile. **[C]**

Spawn **[C]**:
- `SpawnObjectOnTile(tile, item, onlyIfTileEmpty, flags, offset, count,
  srcNetID, allowMerge)` @00598060 / @005998e0: position = `tile.pos + (8,8) +
  offset` (so offset 0,0 centres the box); no clamping.
- Server drops use offset `(GiveOrTake(0,12), GiveOrTake(0,8))`; player drops
  use `(GiveOrTake(0,4), GiveOrTake(0,8))`.
- Packet type 0xe: netID -1 create (count in the float field, item in the int
  field, source netID or -1), -3 modify by object id, -2 remove without
  collector, any other netID = collected by that player. Object ids are
  `++counter` per world; renumbered 1..N on load.

Merge (`ConsolidateObjectsAtTile` @00597b10, enabled by config
`consolidate_drops|1`) **[C]**: among objects centred in the same tile, same
item id and same flag bit 0x04 merge up to the item's max stack
(`ItemInfo+0x6e`); overflow stays as a second object; gems and action-64 (fish)
never merge here. Gems (`ConsolidateGemsAtTile` @0059bfd0): total on the tile is
re-split greedily into 100/50/10/5/1 objects.

Limits **[C]**: player drops are refused when the target tile already holds
>= 20 objects that cannot absorb the stack (different item, or same item with
count sum > 200): "You can't drop that here, find an emptier spot!". No
per-world cap at runtime (load logs above 100 000 and rejects above 300 000).
No timed despawn was found.

Pickup (`GameWorld::HandleObjectActivateRequest` @0059a530, client packet type
0xb) in order **[C]**:
1. Object exists, player alive.
2. `GetDistToTileInTiles(objectTile) <= 10`.
3. Object tile not collidable for this player; Display Box tiles need access.
4. Anti-hack: claimed position within 60 px (config
   `self_reported_dist_to_pickup_to_ban|80`) of the tile centre, else 24 h ban;
   suspended for 10 s after `ScatterItemsOnTile`.
5. `PlayerCanTravel_AStar(playerTile, objectTile)` must succeed.
6. Capacity (`PlayerItems::CanFitItem` @0079aaa0): gems always fit; new item
   needs a free slot; partial pickups take what fits and leave the remainder
   as a new object on the same tile. Full -> silent failure.
7. Gems go to the gem balance (`ModGemsSilent`); items to the inventory;
   remove packet (type 0xe, netID = collector) broadcast to the world; console
   "Collected `w<count> <name>``." plus " Rarity: `w<rarity>``" when rarity < 999.
No ownership timer, no server-side auto-pickup.

Player drop (`GameClient::OnDropItem` @0054ddb0; dialog `drop_item` with
`count` and `itemID`) **[C]**: blocked for 5 s after certain actions ("You
can't drop items right now."), by an active Mini-Mod ("The Mini-Mod says no
dropping items in this world!"), for untradeable/unlimited items ("You can't
drop that." + `audio/cant_place_tile.wav`); drop point = player centre + 24 px
in the facing direction + (rand +-4, rand +-8); the tile there must exist and
not be collidable ("You can't drop that here, face somewhere with open
space."); the point is clamped to [tile+2, tile+29]; main door tile refuses
("You can't drop items on the white door."); negative count -> "Nice try.  You
remind me of myself at that age.". Trash (`OnTrashItem` @0054f050, dialog
`trash_item`): removes items, `audio/trash.wav`, console "<count> `w<name>``
trashed."; unlimited items -> "You'd be sorry if you lost that!".

`GiveItemOrDropIfCant` @00599cc0: gives what fits, drops the rest on the tile
in max-stack chunks with merge. **[C]**

## 6. Locks

Ids **[C]**: area locks Small 202, Big 204, Huge 206, Builder's 4994; world
locks (`IsWorldLock` @007756e0) 242, 1796, 2408, 2950, 4428, 4802, 5260; World
Key 1424. Lock power (`set_lock_power`): Small 10, Big 48, Huge 200, Builder's
200, World Lock 99 999 999. Hits: 10 for area locks, 42 for world locks, reset
5 s (`item_definitions.txt`). Lock extra flag byte (+9): 0x01 ignore empty air,
0x10 disable music, 0x20 invisible music, 0x40 build-only / silence, 0x80
admins-limited / rainbows.

Placement (`GameWorld::OnTryingToUseALockOnSomething` @005ae3a0), private
bubbles in order **[C]**:
1. fg not empty: "Use a lock on a blank tile next to the things you want to
   lock.".
2. Tile index 0: "You can't use a lock here.  Don't ask why.".
3. No-locks world (`GameWorld+0x1a8 & 1`) and not a mod: "This world is a
   special area, user locks can't be used here.".
4. World lock owned by someone else: "This world has been locked with a
   `$World Lock``. Only <owner> can add more locks.".
5. World lock item: other players' locks exist -> "Your `$World Lock`` can't
   be placed in this world unless everyone else's locks are removed."; a world
   lock already exists -> "Only one `$World Lock`` can be placed in a world,
   you'd have to remove the other one first.".
6. Inside someone's area lock (dispatcher pre-gate): only the lock owner may
   place locks: "`w<owner>`` allows public building here, but no locks." +
   `audio/punch_locked.wav`.
Success: `AddTilesThisWouldLock`, `ApplyAndBroadcastLockChange` @00586d10
(packet type 0xf: lock item, owner id, lock x/y, list of child tile indices),
item removed. Area lock: `audio/use_lock.wav` positioned + bubble "Area
locked.". World lock: world-wide `audio/use_lock.wav` and console+bubble
"`5[```w<WORLD>`` has been `$World Locked`` by <name>`5]``", DB owner set.
No level or per-owner count limits.

Area algorithm (`WorldTileMap::AddTilesThisWouldLock(lockTile, power, out,
ignoreAir)` @00742ba0) **[C]**:
```
clear parent of every tile currently parented to this lock
if power >= 10000: return                      # world locks parent nothing
r = 1
while count < power:
    loop:
        best = none
        for x in lx-r..lx+r: for y in ly-r..ly+r:      # x outer, y inner
            t = tile(x,y); skip if out of bounds or t is the lock
            skip if t.parent != 0 or t is a lock or !IsBreakable(t)  # door 6 / bedrock 8
            skip if ignoreAir and t.fg == 0 and t.bg == 0
            skip unless a 4-neighbour is the lock or already parented to it
            d = |x-lx| + |y-ly|; if d < bestD: best = t  # strict <, first wins ties
        if none: break
        best.parent = lockIndex (tile flag 0x02 set); count++
        if count == power: return
    if the pass at this r added nothing: return
    r++
```
Empty air is locked by default; other locks' tiles block connectivity.

Permissions: see 1.3. Summary **[C]**: owner = everything; access list (max
26 users) = build and break but not break the lock, not place locks inside it,
not edit it; public flag (tile 0x80) = anyone builds/breaks but not the lock
tile itself; ghost mods bypass punching, plain mods bypass item use only.
Builder's Lock: with "build only" set non-owners cannot punch ("This lock
allows building only!"), otherwise cannot place ("This lock allows breaking
only!").

Punching another player's lock (`OnPunchedSomeoneElsesLock` @005a2270) **[C]**:
private bubble "`w<owner>``'s `$<Lock name>``." + " (`4No access``)" / "
(`wAccess granted``)" / " (`wOpen to public``)", `audio/punch_locked.wav`; no
damage unless ghost mod. Area locks in a world without a world lock whose
owner (and all access users) have been offline longer than
`days_required_to_delete_lock|179` (and > 60) disintegrate
("`5INACTIVELOCK: ``<owner>'s lock `4disintegrates`` due to last playing
`5<N>`` days ago!").

Breaking **[C]**: owner (or ghost mod) only; world lock refused while
untradeable blocks exist; children lose their parent
(`RemoveAllTilesFromThisLock` @00741ac0); the lock item has the permanent flag
so it always drops itself (2.1 step 6); world lock removal message as in 1.4.
A world lock may be broken while the owner's area locks remain.

Edit dialog (`ClientDialog::OnRequestDialogLock` @00622f00, return
`HandleLockEdit` @006185d0, dialog `lock_edit`) **[C]**: fields `tilex`,
`tiley`, `checkbox_<userID>` (uncheck = remove access), `playerNetID` (player
picker, sends an access request), `checkbox_public` ("Allow anyone to build"),
area locks `checkbox_ignore` ("Ignore empty air") + button `recalcLock`
("Re-apply lock"), Builder's `checkbox_buildonly`, `checkbox_admins`; world
locks `checkbox_disable_music`, `tempo` (20-200 BPM, default 100),
`checkbox_disable_music_render`, button `changecat`, button `getKey`. Non-owner
without access: bubble "I'm `4unable`` to pick the lock."; with access: small
dialog with "Remove My Access". World-lock public toggle broadcasts "<name>
has set the `$World Lock`` to `$PUBLIC" / "`4PRIVATE``".

Access flow **[C]**: owner picks a player in the world ->
`GameClient::SendLockRequest` @00533cc0 (5 s cooldown; target console "<name>
wants to add you to a <Lock>. Wrench yourself to accept." + `audio/secret.wav`)
-> target wrenches self, button `acceptlock`, dialog `acceptaccess` ->
`AcceptLockRequest` @00534100 (owner must still be in the world; max 26) ->
broadcast "<name> was given access to a <Lock>.". Removal messages: "<name>
was removed from a <Lock>.", "<name> removed their access from a <Lock>.";
`/unaccess` (dialog `unaccess`) removes the caller from every lock.

World Key / trade **[C]**: `getKey` needs exactly one lock in the world, no
co-owners, no uncovered floating items, no untradeable blocks; trading the key
calls `GameWorld::ChangeWorldLockOwner` @005a1e00 (clears public, re-applies
the lock with the new owner, same "World Locked by" broadcast).

## 7. World generation

`GameWorld::InitWorld` @005ad130 -> `Terraformer::TerraformAsType(w,h,type)`
@006db710 (0 default, 1 beach, 2 desert, 3 harvest, 4 mars, 5 empty, 6
undersea, 7 cave, 8 jungle). Size 0,0 means 100x60. **[C]**

`Terraformer::MakeDefault` @006d4240 for 100x60 (rand() order preserved) **[C]**:
```
surface = int(60 * 0.4) = 24
all tiles fg 0 / bg 0                                  # rows 0..23 = sky
rows 24..59, all columns: fg 2 (dirt), bg 14 (cave background)
100 times: x = RandomRange(1,99); y = RandomRange(25,54); fg = 10 (rock)
rows 54..59, all columns: fg 8 (bedrock), bg stays 14
 30 times: x = RandomRange(1,99); y = RandomRange(50,52); fg = 4 (lava)
130 times: x = RandomRange(1,99); y = RandomRange(52,54); fg = 4 (lava)
doorX = RandomRange(3,97); tile(doorX,23) = fg 6 (main door), label "EXIT"
tile(doorX,24) = fg 8 (bedrock)
```
Duplicates are not re-rolled; lava overwrites rocks. General size: surface =
`int(h*0.4)`, bedrock from row `h-6`, rocks rows `surface+1..h-7`, lava rows
`h-10..h-9` (30) and `h-8..h-7` (130), door x `RandomRange(3, w-3)`. No
guaranteed items; default weather 0 **[U]**.

Every load **[C]**: tile (1, h-1) is forced to fg 3760 (ghost counter); world
"EXIT" is the lobby type; `ArtificallyAge` applies offline growth. World names:
only a-z0-9, reserved names rejected ("`4To reduce confusion, that is not a
valid world name.``  Try another?"). Spawn point:
`World::GetMapStartPositionWorld(doorID)` @0073ce70 = door with matching id,
else the main door.

## 8. World periodic updates

`GameServer::UpdateWorlds` @004f3500 -> `GameWorld::Update` @005a0330 per world
per frame **[C]**:
- Empty world: unload (with save) 120 000 ms after the last player left.
- Every 3 600 000 ms: `OnHourlyMaint` @00588e30 (daily maintenance check,
  removal of timed tiles older than 86 400 s: 2302, 3554, 3682).
- Every 8 000 ms: `UpdateFires` @0059fd60 (without a Firehouse 3072: up to
  `min(10, RandomRange(1, max(1, fires/5)))` picks; each burns out with 1/7 or,
  while fires < 200, tries 3 spreads with `Random(10)`: 0-1 left, 2-3 right,
  4 down, 5-7 up; with a Firehouse up to 8 fires are put out per pass).
- Every frame: battle, pet battle, ghosts/NPCs, steam, holiday hooks; heart
  monitors refresh on friend online events (`CheckAllHeartMonitors` @0059f570).
- Every 3 000 ms: packet-rate accounting used by `CanEnterWorld`.
- Autosave (`GameServer::UpdateAutoSave` @004f3eb0): every 600 s, queue drained
  one world + one player per 800 ms; unchanged world blobs are not rewritten.
- `OnDailyMaintIfNeeded` @00585620: once per day on first visit.
- No weather cycle, no tree tick, no random block spawns in the update loop.
- `CanEnterWorld` @00589950: max 50 visible players, world ban list, minimum
  level, owner bypass.

## 9. Other tile-interaction families

Packet dispatch (`GameWorld::HandleClientPacket` @005b9050) **[C]**: 0 state /
movement (speed, solid-tile, A* and punch-distance checks; flags 0x40 and
0x10000 = client-reported tile damage), 3 tile change (sections 1-4, 6), 7
tile activate, 10 item activate, 11 object pickup, 18 icon state, 21/22 ping,
23 player punch (`HandlePunchRequest` @005a7220, PvP/zombie/event only), 24
app check, 25 hack report, 33 pet battle, 34 NPC.

Tile activate (`HandleTileActivateRequest` @00598450, type 7) **[C]**: max 50
tiles away plus straight-line A* ("(too far away)"); doors (extra type 1):
locked without access "The door is locked."; label `WORLD:ID` split on ':' ,
main door 6 forces world "EXIT"; password doors -> dialog; otherwise
`SetDesiredDoor` then `OnJoinRequest(world, doorID)` after 500 ms (same-world
doors too). Checkpoints (action 27) -> `SetRespawnPos`. Other touch items:
race start/end 428/430, flag 1622, goal 1658, Legendary Orb 1792, steam
3270/3496/3498, adventure items (128 px reach). Anything else:
`OnZoomCamera` reset.

Item activate (`HandleItemActivateRequest` @0058c8f0, type 10) **[C]**:
clothing (action 20) toggles wear; `AttemptToCombine` @0058be50 converts 100
World Locks 242 <-> 1 Diamond Lock 1796 and similar pairs.

Dispatcher branches found in `HandleTileChangeRequest` (not detailed):
donation box give, mannequin, display block/shelf, geiger charger, toy box,
fish tank port ("You can only place a Port in an existing Fish Tank."),
Lumber Axe 3716 -> Giving Tree, fire hose / water bucket on fire, neutron
gun, steam items, weather machines, jammers, vending machine, dress-up,
mailbox, bulletin, achievement block, challenge flag ("... broke a Challenge
Flag, so all players are kicked out of the challenge!"), battle cage, pinata,
summer surprise, fossil rock/prep ("`2I unearthed a Fossil!``", "`4I smashed a
Fossil!``"), silkworm, heartstone, bunny egg, crystals, pet trainer, burglar,
lobster trap, VIP entrance, heart monitor limit, security camera limit,
checkpoints, faction-war items, tournament items, adventure items.
`ActivateSpecialTile` @005a3fa0 / `ApplyEffectAfterPunchingTile` @005a3980:
dice (action 36: `Random(6)`), roulette 758 (`RandomRange(0,37)` with the
message "<name> spun the wheel and got <colour>N``!"), slots 756 (1/10 win),
clocks, ovens, laboratory. Consumables (`OnUseConsumableItem`, 43 939 bytes)
were only read for sprays.

## 10. Comparison with `server/src`

Our code: `gameplay.hpp` (`World::edit`, `collect`, `tick`), `session.hpp`,
`modern_special.hpp`, `world_store.hpp`.

| Feature | Reference | Our server | Gap |
|---|---|---|---|
| Punch damage per hit | `int(6 + mod)`, item hits and reset seconds from item data | fixed 6, durability/reset from items.dat | implemented (no damage mods) |
| Damage target layer | fg else bg | same | implemented |
| Punch/place reach | <= 10 tiles, 260 px, range box of R*32 around a 20x30 player box, A* path | none in `edit` ("No reach checks"); `lock_reach` only for specials | missing |
| Punch rate limit | `CanPunchAgain`, 300/min | none | missing |
| Edit permission | parent lock else world lock; owner, access, public | world lock + parent via fixture tiles | partial (no area-lock creation, no mod rules) |
| Main door / bedrock protection | action 13/15 unbreakable, fg 6/8/3760 untargetable | ids 6 and 8 rejected | implemented (3760 absent) |
| Switch/door toggle on punch | action 12/31/32/39/45 + id rules | `World::switches` mirrors it | implemented (bg action 22/23 toggle missing) |
| Block break drops | 2/3 gems only, 1/12 block, 1/4 seed; dropless/seedless/permanent flags | always drops the block itself | missing (wrong rule) |
| Gem drops | `Random(20)==0 ?1:0 + Random(q)`, q from rarity; denominations 1/5/10/50/100 | none (`mock_gems`) | missing |
| XP | break `rarity/5+1`, harvest `rarity/5+1`, provider 1; level needs `50*L^2+100` | none | missing |
| Extra drops / essences | per-item records, weighted tables | none | missing |
| Placement checks | must own item, target empty, one-per-world items, world-lock-only, untradeable rules, player-in-tile block | simple empty-layer + inventory; whitelist of actions | partial |
| Background items | actions 18, 22, 23, 28 | action 18 only | partial |
| Seed planting | needs solid tile below; fruit 1..max_fruit-1; seed flag 1/(rarity/4+3) | needs collision 1/2/4 below; fruit fixed 3 | partial |
| Grow time | `seconds_to_bloom` (rarity^3+30*rarity), offline growth | `item_grow_seconds` from items.dat, wall clock | implemented |
| Splicing | recipe from item data, not when spliced/ready, age reset, fruit re-roll | wiki recipe table, rejects ready trees, fruit fixed 4, no "already spliced" rule | partial |
| Harvest | fruit units x `RandomRange(1,mult)`, gems, seed only if flagged, extras, XP | fixed fruit stack + always 1 seed | partial |
| Unripe tree break | 50 % seed back (each ingredient if spliced) | "REJECT harvest: tree still growing" | missing |
| Sprays | 228: +1 h, 1778: +24 h, 1062: +30 d, clamp | all sprays mature instantly | partial |
| Providers | timer, punch yield, 1 XP | none | missing |
| Dropped object position | tile+8+offset, offset (+-12, +-8), 16x16 box | fixed tile*32+8 | partial |
| Drop merge | same item in tile merges to max stack; gems re-split | never merges | missing |
| Drop limits | 20 non-mergeable objects per tile for player drops; no world cap | world cap 6000 | partial (different rule) |
| Pickup | <= 10 tiles, path check, not in solid, partial pickup, gems to balance, "Collected" console | no reach/path, all-or-nothing | partial |
| Player drop | 24 px ahead in facing direction, open tile, not main door, dialog `drop_item` | `/drop` command at player position | partial |
| Trash | dialog `trash_item`, `audio/trash.wav` | `/trash` command | partial |
| Area locks (202/204/206/4994) | greedy Manhattan fill, power 10/48/200 | parent links only readable from fixtures | missing |
| World lock placement | only-lock-owner rules, broadcast message, sound | basic placement, no messages/other-lock rule | partial |
| Lock break | owner only, untradeable guard, children released, broadcast | owner only, children released | partial (no messages) |
| Lock dialog | checkboxes per user, player picker + accept flow, public, ignore air, re-apply, music, key | owner dialog with public + id list, max 128 | partial (max 26, request/accept flow missing) |
| Punching others' lock | owner/access bubble + sound | generic "This tile is locked" | partial |
| World generation | 100x60, dirt rows 24-53, 100 rocks, 30+130 lava, bedrock 54-59, door x 3..96 at row 23 | flat dirt rows 25-58, bedrock row 59, door fixed at 50,24 | partial |
| World tick | unload after 120 s empty, autosave 600 s, fires 8 s, hourly/daily maintenance | tree-mature notification, respawns | partial |
| Doors | `WORLD:ID`, locked doors, password doors, 500 ms join delay | `WORLD:ID`, public flag, door ids | partial |
| Checkpoints | action 27 sets respawn | `checkpoint` field in session | partial (not audited in detail) |
| Fire, ghosts, steam, weather machines, jammers, dice/roulette, vending, display, mailbox etc. | see section 9 | mostly absent (punch jammer flag, weather field only) | missing |

## 11. Open points

- `HandleTileChangeRequest` and `OnUseConsumableItem` need a real decompile
  (fix the Ghidra symbol conflict) before the **[U]** items in 1.4 and 3 can be
  closed: default punch/build range values, the exact player-in-tile rule, the
  role of item flag 0x0200 in breaking ("Only the block's owner can break
  it!"), and the remaining consumables.
- `GameClient::OnJoinRequest` @0053c860 (enter-failure messages, door spawn)
  was only skimmed.
- Whether `ItemInfo+0x64` is truly shared between lock power and max fruit.
- 5.63 behaviour is not established by any of this; these are historical
  server rules to be checked against live captures before being called parity.
