# Dungeons and finder items

Static work only: nothing was run, and no live dungeon was seen. **C** = read in the 5.63 dump;
**5.43** = read in 5.43 only, unverified in 5.63; **I** = inferred.

## Finder items

`OnMagicCompassTrackingItemIDChanged` (`14055b410`, C) stores an item id at GameLogicComponent
+0xe8. Two places read it:

| Reader | What it does | Client |
| --- | --- | --- |
| pickup filter `140553440` (C) | the magnet collects only that item | `network/session/pickup.rs` |
| `RenderGUIItem` `1404383a0` (C) | item 8304 (Magic Magnet) shows the followed item over its icon, only at the scale of the inventory window (`140769100`) | `finders.rs` |

There is no arrow, glow, distance or client packet. The other items whose names suggest a finder
(Sonar Bracelet 1232, Geiger Counter 2204 and its relatives, Architect's Compass 6218,
Quadriscanner 6530, Anomalizing scanners 6938-6944, Treasure Maps 7592-7602, Loot Detector 9096,
Magical Captain's Compass 10620, Alien Scanner 11406) have no branch of their own in the 5.43
client apart from how the Loot Detector is worn, so what they do is decided by the server (I).

## Two dungeon systems

**The PvE rooms never run.** `World::IsDungeonWorld()` needs server protocol 999999 (5.43), as in
`npcs.md`; `OnSetDungeonToken` (`14055f0b0`, C) sets the tokens to 0 below it. Not built.

**Dungeon worlds run.** `GameLogicComponent::IsDungeonWorld(min)` needs terraform type 25 (world
+0x220, read in `140ed76a0`, C) and a server protocol of at least `min`: 0 for the panels, 217 for
the simulation. Captured live servers report 227. The command mode and message 12 need 229 and are
not built.

### Messages

| Type | Direction | 5.63 | Meaning |
| --- | --- | --- | --- |
| 9 | in | `140abc3f0`, `140535960` (C) | snapshot: time, objects of 8 bytes, players of 24 |
| 10 | in | `140abb030`, `140535410`, `140abb0b0` (C) | events: shots, new and deleted objects, abilities, moves, fixed objects |
| 11 | out | `140527650`, `140abd270`, `140535be0` (C) | one input for each 33 ms step, unreliable: left 1, right 2, jump 4, down 8 |
| 10 | out | `140535e80`, `140abd1a0` (C) | the player's shots, reliable |

The client shows the server's world 250 ms late (`140abe9b0`, C) and slides places between two
snapshots (`140abe180`, C; `140ab9cb0` does not decompile, so 5.43). It simulates its own avatar
ahead and, when the server's answer differs by 2 pixels or more, starts from that and repeats the
later inputs (`140abd7b0`, C). Ordinary physics, movement packets, tile contact and pickup are off
meanwhile (`140562b30`, C).

`dungeon_physics.rs` cites its constants. The order inside a step is 5.43. That the two timers of
a deadly tile (`1404e74b0`: 1 s without input, 3 s without a second death) run down with the steps
is I; no death is shown for it, because that function only sets the timers.

The bits of a player's state come from `SetVisualState` (`140522e20`, C). A punch
(`IsDungeonPunchActive` `140b78060`, `UsedDungeonPunch` `140b91f10`, `AddSpecialAbility`
`140c0e640`) and the boss line (`140b57140`) are 5.43.

### Server calls

| Call | 5.63 | Effect |
| --- | --- | --- |
| `OnSetDungeonXMLIndexes`, `OnSetNpcXMLIndexes` | `140b0d850`, `140b0d6a0`, `140b0c310` (C) | names behind the numbers of NPCs, effects and abilities, from 1, written over the installed lists |
| `OnSetDungeonWorldInfo` | `140b0d6c0` (C) | number of bosses that share the health shown |
| `OnSetDungeonSouls`, `OnModDungeonSouls` | `140b77d20`, `140b77ce0` (C) | the souls in the panel |
| `OnPartyUIUpdate` | `14055bb50`, `140786940` (C) | three party members, in any world; a press sends `action\|pveprofile` (5.43) |

The left panel (`140b77560`, C) shows health and lives of each player. The backpack button sends
`action|dungeonBackpackClicked` (`140b77d60`, C).

## The 5.43 functions named Dungeon or PartyUI

| Functions | State |
| --- | --- |
| `GameLogicComponent::IsDungeonWorld`, `OnUpdateDungeon`, `NetAvatar::OnUpdateDungeon`, `IsDungeonPunchActive`, `UsedDungeonPunch` | ported: `dungeon.rs`, `dungeon_physics.rs`, `network/session/dungeon_session.rs` |
| `OnlineGameController::OnDungeonXMLIndexesSet`, `DungeonContext`, `DungeonInfoModel`, `DungeonPlayerInfo`, `DungeonPlayerInfoModel`, `DungeonWorldUIController` | ported: `dungeon_view.rs`. Missing: the health particles (`PlayHealthParticlesIfItsNeeded`) |
| `OnPartyUIUpdate`, `PartyUIMenu.c`, `PVEPartyUIHelper` | ported: `party_ui.rs`. `UpdateHPBar` has no caller that fills the bar |
| `World::IsDungeonWorld`, `OnSetDungeonToken`, `PlayerItems` (`HasDungeonWeapon`, `IncreaseDungeonItem`, `ReduceDungeonItem`, `SlotCountForDungeon`, `isAllowedToAddDungeonItemSlot`), `ItemInfo::IsNeedToCheckDungeonFlag` | not needed: PvE rooms, protocol 999999 |
| `DungeonWorldInfo` getters | not needed: they return constants |
| `Background_Dungeon` (weather 52, 5.63 `1402771d0`) | blocked: its `dun_*.rttex` art is not in the installed game |
| `Rml::*`, `MakeUnique`, `dynamic initializer/atexit` | not needed: library and compiler code |

## Shots, slashes and hits

`GameData/WorldRenderers` holds one file for each effect; `dungeon_shots.rs` reads them.

| Behaviour | Evidence |
|---|---|
| A shot with the local player's net id is passed over; the others start at `Position`, aimed at `TargetPosition`, with `FacingLeft` and the seed | confirmed in 5.63, AddRenderObject `140ab8090`, called from ProcessEvents `140abb0b0` |
| `useTargetDir`: velocity = length of the velocity x direction x life time | confirmed in 5.63, UpdateEmitterCallback `140aa1a30` (system +0x4380) |
| Only a particle with `collisionDamageAmount` other than 0 gets a box | confirmed in 5.63, `140aa1a30` (particle +0x134) |
| `OnCreate` and `Update` systems run at the start, `OnHit` systems where something was hit | 5.43 only, unverified in 5.63 (`1410144b0`, `141014130`) |
| A box with `WORLD_TILES` that ends on collision is tested against solid tiles, then against boxes whose flags match both ways | 5.43 only, unverified in 5.63 (`140b58330`) |
| A hit starts the hit systems; `destroyOnCollision` (on unless a file says no) ends the particle and the shot's object, so the other pieces leave no mark | 5.43 only, unverified in 5.63 (`140b58050`) |
| Flag values: tiles 2, projectiles 4, players 8, enemy projectiles 16, enemies 32 | names in 5.63 (`1415f6148`); values 5.43 only |

The random numbers are not the original's, so shots with random parts can differ from the server's.
`SpawnNPC` rules belong to the server. Effects that run until somebody stops them (the tile marks of
weapons) are not started by a shot.

## The start window

`OnDialogRequestRML` with `show_dungeon_start_ui` and a JSON text opens it (`140b45f2f`,
`140b4a750`, C). `dungeon_start.rs` holds the rules, `dungeon_leaderboard.rs` the league table that
lies over it, the two `_view.rs` files draw them from the installed `DungeonStartUi` and
`Leaderboard` files.

| Part | 5.63 | What it does |
| --- | --- | --- |
| data | `140bb69d0`, `140bbba20` (C) | cost, scrolls, pass, league, warning and the challenges; a key that is missing keeps its default, but `Challenges` must be a list |
| Start, Invite Friends, Buy (scroll, pass) | `140bbdfe0`, `140bbe4b0`, `140bbe100`, `140bbe330` (C) | send `action\|startdungeonbtn`, `showdungeoninvitefriends`, `purchase_dungeon_scroll`, `purchase_dungeon_pass` and close the window |
| Close | `140bbe460` (C) | closes, sends nothing |
| button of a challenge | `140bbc6b0` (C) | `activatedungeonchallenge` or `giveupdungeonchallenge` with `\|chalid\|n`; `claimdungeonchallengerewards` with `\|questid\|n` and `\|isChal\|0 or 1`, which also closes the window |
| `OnDungeonChallengeActivate`, `OnDungeonChallengeGiveUp` | `140bbe5c0`, `140bbdfa0` (C) | the server starts or stops a challenge; a click alone changes nothing |
| ends of the countdowns | `140bba900`, `140bba830`, `140bba9d0` (C) | the scroll timer shows `--`, the pass can be bought again, the cooldown gives way to the usual warning |
| League Standings | `140bbe220`, `140baa960` (C) | opens the league table, which asks for the places around the player |
| request | `140bb1770` (C) | `action\|dungeonleaderboard_getrange`, `startIndex`, `endIndex`, `relative`; given up after 5 s (`140bb2460`) |
| scrolling | `140bb04c0` (C) | within 5 pixels of an end, the ten places before (0.5 s after the last request) or after it (0.25 s) |
| `OnDungeonRankData` | `140bb2450`, `140bb0fe0`, `140bb2980` (C) | adds the places, all keys required; more than 100 drop at the far end |
| zones | `140bae710` (C) | who moves up or down, from the percentages |
| prizes | `1405e5ce0` (C) | from the installed `DungeonLeaderboardRewards.yaml` |

Assumed (I): the JSON is the call's second argument; a mistake in it still opens the window; the
cross and Escape on the league table only close the table; a grey Start cannot be clicked (its
handler does not check, the style takes the pointer away); a countdown of 0 seconds ends at once;
after more places arrive, the old first or last one stays at the edge of the view.

## Still missing

- Of the shots (`dungeon_shots.rs`): the arm of an avatar that the server lets fire turns to the
  target in the original (`140ab8090`, avatar +0x1cc); monsters whose state changes what they
  collide with (`CollisionFlag` and `CollisionType` in their states) keep their first values here;
  a beam's box stays at its start; a slash marks what it hits once, not repeatedly.
- The `ParticleSystems`, `ItemIdRender` and the line between a crystal and its shield of
  `GameData/NPCRenderers`.
- A live check of the start window and its league table: the data they were tested with is made up.
- A live check of the movement against a real dungeon.
