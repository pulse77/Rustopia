# Pet battles

`client/src/pet_battle.rs` ports `ClientPetBattle` and the battle half of `PetRenderData`. The
bodies come from the named 5.43 code. Their float constants were all found in the matched 5.63
functions; the logic was not otherwise re-checked in 5.63. Nothing was compared with the running
original.

## The packet

Game packet 33. The 5.63 handler is `0x140550660` and `ClientPetBattle::Init` is `0x14082ac10`.
Offsets are from the start of the packet body; `f` is a float.

| Name | Offset | Meaning |
|---|---|---|
| event | +3 | see below |
| `a` | +4 | net ID (event 0) or side 0/1 |
| `b` | +8 | target side, status, or the side of a special effect |
| battle | +0x2c | battle ID |
| `c` | +0x30 | item, amount, on/off or kind |
| `d` | +0x14 | stacks, life left, result or lockout |
| `f` | +0x28 | time in ms, or damage flags |

| Event | What happens |
|---|---|
| 0 | Player `a` shows pet `c` while wearing a Battle Leash |
| 1 / 2 | A battle starts (state payload) / ends |
| 3 | Swap: `c` new pet item, `d` power lockout, `f` swap cooldown |
| 4 / 13 | Front / back pet of `a` uses power `c` on `b`: result `d`, cooldown `f` |
| 5 | Status `b` added (`c` = 1, `d` stacks, `f` ms) or removed |
| 6 / 8 | Front / back pet takes `c` damage, `d` life left. Flags `f`: 1 thorns, 2 critical, 4 claws, 8 flames |
| 7 / 9 | Front / back pet heals `c`, `d` life left |
| 11 | Battle weather `c` |
| 12 | Special effect `c` (0 confetti, 1 soda spray) for side `b` |

The client sends event 10 (battle ID at +0x2c, choice at +0x30: 1-3 powers, 4 swap).

## State payload

Little-endian. A string is a u16 length and its bytes.

- u32 weather.
- Two sides: name; net ID (i32, -1 for a Pet Trainer); tile x and y (one byte each); swap
  cooldown (i32 ms).
  - Two pets: name, life, max life, then three times power item and cooldown (all i32).
  - Ten statuses: kind (u32), stacks (u8), time left (i32 ms).

A battle naming a player who is not in the world is dropped.

## How the pets move

Each fighter has an action, a timer and a start and end point: 1 back, 2 front, 3 dead, 4 charge,
5 shoot, 6 stream, 7 splat, 8 dance, 9 hit, 10 punch, 11 idle, 12 leap, 13 hop, 14 hop and splat,
15 comet. A power's `AnimType` picks the action. `Battle::update` moves the pets, counts down
cooldowns (rush doubles the speed, mired halves it) and adds status particles every half second.

## HUD and input

- Side names, two life bars per side, and the last power's name under its owner.
- The quick slots become three powers and the swap, with cooldown seconds and the queued mark.
  `C_FRAME` n is column n%3, row n/3 of `gui_itembox.rttex` (checked by colour in the installed
  sheet).
- Walking, jumping and touching the world are off while the local player is fighting.
- The local player's battle plays the gong and music, flashes the sky and may replace the weather.

## Pet definitions

Read in place from the installed game's `GameData/BattlePets/BattlePets.xml`; never copied into
the repo. The file names pets by item constant; `client/src/battle_pet_ids.txt` maps the names to
item IDs. Without the game there are no definitions.

## Tests

- `client/src/pet_battle_tests.rs`: the XML reader, start and end, a power with damage, statuses
  and swap, the leash pet, and which pets have art. Most return early without the installed game.
- `a_pet_battle_between_players_runs` in `client/src/network/trade.rs`: a live test with two
  players against our C++ server (ignored by default, listed in `server/integration.py`). It
  passed.

## Gaps

- Silkworm pets (class 21, 9 battle pets) are not drawn.
- 7 pets described by ItemRenderers XML are not drawn: 15278, 15336, 15338, 15394, 15592, 15606
  and 16090.
- `ParticleV2` power effects (`PowerParticleV2`, `HitParticleV2`) are not shown.
- The original keeps avatar pointers; here a battle ends when its player leaves.
- Not compared with the running original.

## Server faults

Found by the live test; the client does not copy or work around them.

- The server sends the Pet Trainer tile (3554) without its extra data, which 5.63 `Tile::Set`
  (`0x14069c340`) makes the client read. A trainer battle therefore cannot be tested live. This is
  the same fault as with the Game Generator (1660).
- `number()` in `server/src/pet_battles.hpp` does not accept the trailing `|` that dialog replies
  carry in `embed_data` fields (`netID|N|`), so the wrench dialog's challenge button does nothing.
  The test sends the reply without the bar.
