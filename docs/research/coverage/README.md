# Original-function coverage table

This table maps every original game function, as named by the 5.43 PDB, to its 5.63 and 2.994
addresses and to the places in `client/src` that refer to it. Use it to see which parts of an
original class the Rust client already reproduces, and which it has not touched.

Generated 2026-12-21 from the matches in `docs/evidence/5.43-names/`. Static data only.

## Files

| File | Content |
| --- | --- |
| `coverage.tsv` | One row per original function (18,692): class, method, 5.43 / 5.63 / 2.994 entries, status, number of Rust citations, up to six `file:line rust_fn` places |
| `classes.md` | Per-class counts for the classes the client cites |
| `unresolved-citations.tsv` | Addresses cited in `client/src` that map to no named function, with the reason |
| `coverage-status.tsv` | **Hand-maintained.** Reviewed status per function: covered / partial / missing / n/a, with a note |
| `build_coverage.py` | Regenerates the three generated files |

## Current numbers (2026-12-21)

- **18,692 original game functions.** Compiler-generated names (lambdas, unwind funclets,
  static initializers) and third-party libraries (`std`, `boost`, `bgfx`, `Rml`, `YAML`, …) are
  left out.
- **7,095 have a 5.63 match.** Entries ending in `?` in the TSV are medium-confidence matches,
  which were not applied in Ghidra.
- **409 are cited by the Rust client, across 83 classes.** The most cited are
  `WorldRenderer::DrawTile`, `GenericDialogMenuAddScrollContent`,
  `LevelTouchComponent::HandleTouchAtWorldCoordinates` and `Tile::IsCollidable`.
  - `NetAvatar`: 63 of 227 cited.
  - `GameLogicComponent`: 23 of 242.
  - `Tile`: 18 of 129.
  - `WorldRenderer`: 15 of 91.
- **Reviewed status** (rows in `coverage.tsv`): 362 covered, 302 partial, 617 missing, 185 n/a.
  The other rows are not reviewed.
- **251 citations do not resolve.**
  - 74 are addresses with no version marker.
  - 18 are 5.62 addresses; no 5.62 name map exists.
  - 111 are in functions that have no name in any build.
  - 36 point at data (no function there).
  - 12 are 5.43 addresses outside the game functions.

## Reviewed classes

### NetAvatar (2026-12-20)

All 227 `NetAvatar` methods have a status in `coverage-status.tsv`: **15 covered, 43 partial,
114 missing, 55 n/a**. This is a static review: 5.63 (or 5.43 where no 5.63 match exists)
decompilation was compared with the Rust code by reading both. Nothing was run, so "covered"
means the code paths match on paper, not that runtime parity was measured.

How the rows were decided:

- The movement, jump, tile-contact, tile-over, presentation and setup methods (about 70) were
  compared branch by branch. Each note names the 5.63 address, the Rust function and what is
  left. Several proposed 5.63 matches were checked on the way: `OnSetPos` (`0x14051cd90`) is
  wrong, `ResetPunch` sits at `0x1405215d0` under the wrong Ghidra name `GetBaseApp`, and
  `ProcessDoubleTapInput` and `..._CheckDoppelgangerProjector` are inlined in 5.63.
- Accessors of 40 bytes or less, ECS/packet plumbing, the destructor, the debug check and the
  anti-cheat `DataUpdate` are `n/a`.
- Methods for features with no Rust code at all (found by grepping `client/src`) are
  `missing`, with the feature named: music blocks, architect/build grids, dungeons, races,
  transmutation, paintball, disguises, role icons, death/respawn animations, punch fuel and
  power-up charge, pulling machines, double-tap dash, being punched by players, punch-key
  targeting and about 25 item-specific avatar effects.

**Closed on 2026-12-20** (now 22 covered, 40 partial, 110 missing, 55 n/a), each with a Rust test:

- Double-tap dash: packet-45 bit 1, `ProcessDoubleTapInput` and the 250 ms ±700 dash
  (`avatar.rs` `DoubleTap`). The dash particles are not modelled.
- Rayman's Fist (hand 5480) punch charge: the press starts a charge and sends nothing, levels at
  500/1000/1500 ms report flags `0x1000800`, the pointer release sends one fist request with flags
  `0x800800`, and hurt, death or state bit 16 drop it (`ResetPunch`).
- Movement packet: `0x200000` while wall-hanging and `0x20000` on ice.
- No pickups while a ghost (state bit 0).

**Second pass, 2026-12-20** (now 33 covered, 47 partial, 92 missing, 55 n/a):

- Walking onto tiles: the single-use activation tiles, race start/end flags, Valhowla, the 3270
  bounce, 3496, the 5244 sound and the last-portal reset; planting and harvesting shoes.
- `/shy` and `/grumpy`, the `0-0` and `-_-` smileys (face artwork not recovered).
- `SetCountry`: badge flags, the legend rules and the badge flag icons.
- 24 more per-avatar callbacks (`OnDataConfig`, `OnWepSfx`, `OnDisguiseChanged`, races,
  countdowns, paint sounds and others), mostly stored state.
- `OnSetPos` and `OnKilled` resets; any `OnSetFreezeState` value.

The five 5.63 body emotes (`/dance2`, `/dance3`, `/march`, `/sassy`, `/smh`) followed.
Then: being punched by another player (`OnPunched` knockback and the 0x17 hit report), the
`OnTouchedDeadly` freeze gate, and corrected rows for slippery clothing (already ported), `IsStuck`
(never called) and eight callbacks the client already stores. Pulling Machines now pull the local
avatar. The camera follows the death position (`GetVisualPosition`, including the MAW weather
drift), springs and paint share one 150 ms audio gate (`CanPlayAudioAgain`), and the three smell
handlers are n/a (no references in 5.43). With the save's `useSpacebarForPunch`, Space now runs
the native punch-button path (`OnPressedPunchButton`). `CheckData`, `DrawTiles` (a misleading
PDB name), `ItemChecker`, `TileChecker` and `CanMessageT4` are anti-cheat reports like
`DataUpdate`, and `SetOnlineID` only clears its argument: all n/a. Paintballs now tint the skin
for 60 s (`OnAvatarBePaintBalled`). Role icon and skin changes are stored, and the existing icon-state
broadcast is credited to `SetAndBroadcastIconState`. The client now answers
`OnRequestPlasmaGlobeHeartLocalHour` with the local hour, and stores seven more per-avatar callbacks
(balloon and plasma globe styles, May 2019 flags, fashion show, tea soaked, faction data, item
tags). Twelve cosmetic callbacks (render-object variables and hat/paddle/piano wings state) are
stored too, though nothing draws them yet. `BombDetonated` now kills the local avatar within one tile
and plays the explosion (bound to that name by 5.43 `SetupAvatar`). Every callback `SetupAvatar`
registers is now at least stored: the daylight dragon, the Infinity items (raw) and item variables were
the last. Owned death/respawn animation masks now clear unowned choices. NetAvatar is now 40 covered, 87 partial, 35 missing, 65 n/a.

Still open in features the client already has: the face artwork for moods 25..28, team gates and adventure tiles, the Rope
Piton, name-label badges and title icons, and 27 item-cosmetic callbacks. None of the changes
above was compared with a running original client.

## What "cited" means

"Cited" means only that a Rust comment refers to the function. It does **not** mean the
behaviour matches. Record reviewed results in `coverage-status.tsv`; `status` in the TSV then
shows the reviewed value. A citation can also be a "differs from" note.

Citations are found in comments in three ways:

1. **An address after a version marker.** For example `5.63 140506950`, `Windows 14024b4bc`
   (Windows means 2.994 in this code base) or `5.43 140ac2c40`. The marker can be earlier on
   the line, or earlier in the same comment block. The address may point anywhere inside the
   function. A 5.63 address resolves through the 5.43 → 5.63 matches, falling back to the
   earlier Android name. A 2.994 address resolves through the 5.43 → 2.994 matches.
2. **An unmarked address past the end of the 2.994 image (last function ends at `0x14031f695`).** These are treated
   as 5.63 and labelled "version assumed".
3. **Original names:** `Class::Method`, or a bare method name of 8 or more characters that only
   one original function has (constructors count only by qualified name).

**Rule for new code:** cite the original as `5.63 0x…` or `Class::Method`. Then the table picks
it up without review.

## Regenerate

`build_coverage.py` needs the ranges exported from Ghidra (`ExportFunctionRanges.java`). These
live outside the repository, in the 5.63 snapshot's `match-5.43` folder:

```powershell
python docs/research/coverage/build_coverage.py --analysis "$env:LOCALAPPDATA\GrowtopiaRewrite\analysis\5.63-runtime\snapshot-20261217T153153340Z\match-5.43"
```

It runs in about 10 seconds. Rerun it after adding citations or editing `coverage-status.tsv`.

## Limits

- The 5.43 PDB is the list of names, so functions added after 5.43 have no row.
- 11,597 rows have no 5.63 match; the code changed too much between the builds.
- A bare-name citation can be a false positive, for example a comment that says what the code
  does *not* do. Spot checks of the top 70 cited rows found none.
- 2.994 matches: 979 high and 1,365 medium. All five hand-identified 2.994 functions were matched
  (`truth-2.994.tsv`; `ProcessJumpKey` only at medium confidence).

### GameLogicComponent (started 2026-12-20)

Review in progress. Handled so far: `OnUpdateRespawnTimeout` / `HasDeathRespawnTimeout`, which
make adventure-collision item 13014 solid only during a respawn timeout (collision and its open
look), and `OnReceivedTodaysDate` (stored). Rows also record why the currency, mission timer,
storyline and chat tab callbacks are still missing. The item effect callbacks are partial: only
mode 7 (flight to a named screen element) is not ported. `OnSetDungeonToken` is n/a: it
is gated on a protocol number no server sends.

Camera and weather: `OnZoomCamera` now raises the current zoom to half the best zoom and eases
with Proton's smoothstep instead of linearly; `OnSetCurrentWeather` also refreshes a repeated
weather 82, which `weather::refreshes` had left out.

### Particles and world NPCs (2026-12-21)

Every `ParticleSystem`, `Particle`, `ClientNPCList` and `ClientNPC` row has a status, along with
`NetAvatar::OnGrowgaBump` (now covered; NetAvatar is 43 covered, 87 partial, 32 missing, 65 n/a),
`NetAvatar::OnTouchedDeadly`, `GameLogicComponent::OnParticleEffect`, `HandleNPCEvent` and
`SendNPCPacket`. Static review only; look and timing were not compared with the running original.
See [particles.md](../particles.md) and [npcs.md](../npcs.md). Older rows that say a function
needs the particle or NPC subsystem have not been reviewed again.
