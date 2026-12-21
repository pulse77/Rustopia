# Server parity audit: playmods, item effects, item data, store, achievements

Scope: equipment effects, consumables, data files, store, achievements and daily bonus of the
historical Linux game server, compared with `server/src/` of the standalone C++ private server.

Evidence and method

- Reference binary: `references/server-binaries/SomeSandboxGameBinary/server` (ELF x86-64, symbols kept),
  Ghidra export in `references/server-binaries/ghidra_srv/out_server/` (`by_class/*.c`, `functions.tsv`).
  Data files beside the binary: `config.txt`, `local_config.txt`, `item_definitions.txt`,
  `goal_definitions.txt`, `detailed_stats.txt`. All of it is git-ignored reference material.
- Static analysis only. Nothing was run. Tables built by constructors (`PlayModDB::PlayModDB`,
  the `gConsumables` initializer, `ItemInfoManager::HackInSpecialProperties`) were recovered by replaying the
  constructor's disassembly (objdump) and reading string constants from the ELF, because the Ghidra C output
  drops the arguments of many `std::string::assign` calls.
- The reference speaks an **old protocol** (client 2.7x per `config.txt`). Rules, tables and strings are the
  finding. Byte layouts and flag bits are "historical server" evidence and must be confirmed against the
  5.63 client before they are relied on.
- Labels: **C** = confirmed in the decompilation/disassembly or the data file. **I** = inferred from names,
  values or usage. **U** = uncertain / not audited.
## 1. Playmod system

### 1.1 What a playmod is (C)

A playmod is a row of the static table `PlayModDB` (206 rows, index = `ePlayModType`, row 0 is empty) that a
player holds in one of **12 slots** (`PlayModManager`, slot = 0x20 bytes, slots at `this+0x10`). A slot stores
the type (byte 0), the granting item id (short +2), two scratch values (+4 float, +8 int), a start `time_t`
(+0x10), the duration in seconds (+0x18, 0 = permanent while worn) and the seconds played at grant (+0x1c).

`PlayModDBInfo` row layout (0x60 bytes), from `PlayModDB::PlayModDB @ 007f2d70` and its readers:

| off | field | meaning | read by |
|---|---|---|---|
| 0x00 | name | shown as `` `$name`` `` in console lines | `PlayMod::InitClothesMod`, `RemoveMod` |
| 0x08 | duration (s) | default timed duration; 0 = no timer | `PlayMod::InitItemMod @ 007ed410` |
| 0x10 | on message | console text when added | `InitItemMod`, `InitClothesMod` |
| 0x18 | off message | console text when removed (empty = silent) | `PlayMod::RemoveMod @ 007ee140` |
| 0x20 | skin colour | 0xffffffff = none; otherwise the skin is re-sent on add and remove | `InitModBase @ 007ece80` |
| 0x24 | state flags | OR-ed into the client state flag word (`GameClient+0x46c`) | `InitModBase` |
| 0x28 | punch effect id | -1 = none; last non-zero one wins; byte 1 of the state packet | `GetActiveMods` |
| 0x2c | punch damage add | added to base 6 (see 2.1) | `GetActiveMods @ 007f1c90` |
| 0x30 | punch range add (tiles) | summed, capped at 2 | same |
| 0x34 | punch strength add | knock-back, base 200 | same |
| 0x38 | build range add (tiles) | summed | same |
| 0x3c | gravity add | base 1000; negative = higher jump | same |
| 0x40 | speed add | base 250 | same |
| 0x44 | water speed add | base 125 | same |
| 0x48 | acceleration add | base 1200 (no row sets it) | same |
| 0x4c | fire damage multiplier add | base 1.0, floor 0.5 | same |
| 0x50 | sound | played positioned when the mod is added | `InitModBase` |
| 0x58 | icon item id | item shown for the mod in the mods dialog (not the granting item) | `GetActiveModDetailsForDialog @ 007f0ce0` (I) |
| 0x5c | byte | set only for Curse (13) and Duct Tape (21) | U (likely "survives relog / admin-applied") |
| 0x5d | byte | set on most consumable-applied cosmetic mods | U |
| 0x5e | removal priority | default 5. When all 12 slots are full, `KillWeakestSlot @ 007ef2e0` removes the timed mod with the least time left, trying priority 5 first, then 4..1. Priority 0 is never evicted | C |

`PlayModDBInfo::RequiresClientNotifications @ 007f2c20`: true when any of 0x2c..0x4c is non-zero, punch effect
is set, flags are non-zero, or the icon item is 4590 or 5262. When true, add/remove calls
`GameClient::SetSendCharModFlagsASAP @ 00513120`, which re-broadcasts the character state.

### 1.2 Granting and removing (C)

- **Clothing → playmod** is a field on the item record (`ItemInfo+0x88`). It is not in `item_definitions.txt`;
  it is hard-coded in `ItemInfoManager::HackInSpecialProperties @ 007719f0` through
  `ItemInfoManager::ActivatePlaymod(item, mod) @ 007719b0` (389 assignments, table in 1.5).
  One item grants at most one playmod.
- Wearing: `PlayModManager::OnWearClothes @ 007f02d0` takes the first free slot (or evicts with
  `KillWeakestSlot`) and calls `PlayMod::InitClothesMod @ 007ed060`: duration 0, console line
  `<on message> (`$<name>`` mod added)`. Items 3068 and 1272 also play `audio/siren.wav`, 3108 plays `audio/ch_start.wav`.
- Removing: `PlayModManager::OnRemoveClothes @ 007f0460` removes every slot whose stored item id equals the
  removed item. `PlayMod::RemoveMod @ 007ee140` sends `<off message> (`$<name>`` mod removed)` (only when the
  off message is non-empty), restores the skin colour, plays `audio/dialog_confirm.wav`, clears the mod's flag
  bits that no other active mod or item effect still sets (`PlayModManager::GetFlagsToRemove @ 007f2720`,
  `ItemEffectManager::GetFlagsToRemove @ 004c4fe0`) and re-sends the state.
- Consumables and server events: `PlayModManager::AddItemMod(item, target, source, profile, seconds) @ 007ef7e0`.
  Uses the same `ItemInfo+0x88` field of the consumed item. Rules:
  - If the player already has that mod, the slot is reused (no stacking): only the mod's sound is replayed.
  - Food mods are mutually exclusive: adding one of types 60, 175-181, 184, 190 first removes every other one
    (`IsFoodMod @ 007f26f0`).
  - Pineapple magic mods 112-115 and 186-189 are exclusive: holding any gives the private bubble
    `I already have Pineapple Magic!` and the add fails.
  - `seconds` 0 means "table duration". Console line:
    `<on message> (`$<name>`` mod added, `$<time left>`` left)` (`PlayMod::InitItemMod @ 007ed410`).
  - Special cases in `InitItemMod`: mod 12 (Fireball) kills the target; item 278 (Curse Wand) kills the target
    and sets their forced world to `HELL`; mod 19 (Valentine) broadcasts
    `` `4>> `#A`` is now `#B``'s valentine!`` ``; mod 67 (Spikeproof) suspends hack checks for 25 s.
- Expiry: `PlayModManager::Update @ 007f0820` ticks once per second; `PlayMod::Update @ 007eeea0` removes a
  timed mod when `start + duration < now`. Mod 1 (Cheerful Giver) spawns a gem from the player every tick.
- On world entry `PlayModManager::OnEnterWorld @ 007f1a80` re-applies skin/flags; `VerifyAndFixData @ 007f1f00`
  drops clothing mods whose item is no longer worn (not read in detail, I).

### 1.3 How the state reaches the client (C for the historical server)

`GameClient::SendCharFlags(target) @ 00526680` builds a 56-byte `GameUpdatePacket` of **type 0x14 (20)** and
either broadcasts it to the world or sends it to one peer (ENet message type 4). Our `character_state.hpp`
already emits the same packet; offsets below are packet-relative without the 4-byte message type.

| off | size | value |
|---|---|---|
| 0 | u8 | 0x14 |
| 1 | u8 | punch effect id (low byte; also kept in `GameClient+0x844`) |
| 2 | u8 | 0x80 + build range add |
| 3 | u8 | 0x80 + punch range add (capped at 2, so 0x80..0x82) |
| 4 | i32 | net id |
| 12 | u32 | `AchievementManager::GetExtraStat(0x8d)` (U) |
| 16 | f32 | water speed (125) |
| 20 | u32 | state flags |
| 24 | f32 | acceleration (1200) |
| 28 | f32 | punch strength / knock-back (200) |
| 32 | f32 | speed (250) |
| 36 | f32 | gravity (1000) |
| 44 | u32 | `GetExtraStat(0x82)` (U) |

Computation: start from 250 / 1000 / 1200 / 200 / 125, damage add 0, fire multiplier 1.0; add every active
playmod (`PlayModManager::GetActiveMods @ 007f1c90`; **High Jump, mod 6, counts once** even if several jetpacks
are worn) and every item effect (`ItemEffectManager::GetActiveEffects @ 004c4e80`). Clamps:

- speed: ≤ 0 → 0.01; > 430 → 430; < -240 → -240; final floor 10
- water speed: ≤ 0 → 0.01; > 245 → 245
- gravity: final floor -60
- fire multiplier: floor 0.5; punch range add: cap 2
- mod 174 (Dragoscarf) adds +2 damage when damage add < 1; mod 193 (Lightning Trails) adds +60 speed when
  speed ≤ 250.1 (i.e. only when nothing else boosts it)
- supporter: flag 0x1000000 is OR-ed in when settings bit 0x800000 is set and bit 0x80 is not
- Xenonite Crystal in the world (mod 86 is given to everyone inside) can force/deny abilities and sends a
  private bubble starting `Xenonite has changed everyone's powers! ` with fragments such as
  `` `6Double Jump blocked!`` ``, `` `6High Jump blocked!`` `` (gravity ≥ 1000), `` `6Strong Punch blocked!`` ``
  (strength 200), `` `6Super Speed blocked!`` `` (speed 250), `` `2Long Punch granted!`` `` (range 2),
  `` `2Long Build granted!`` `` (build 1); forced values: high jump 700 gravity, strong punch 500, speed 310,
  fire multiplier 0.5.

State flag bits set by playmod rows ("historical server" evidence; bit names are I, from the mod that sets them):

| bit | set by | meaning |
|---|---|---|
| 0x1 | Ghost in the shell (3), `GameClient::SetGhostMode @ 00518610` | walk through blocks (mod ghost) |
| 0x2 | Double Jump (5), Legendbot (71), Dr. Destructo (47) | double jump |
| 0x4 | The One Ring (76) | invisible |
| 0x10 | Mark of Growganoth (51), cult hoods (84, 140) | no face |
| 0x40 / 0x80 | Devil Horns (8) / Angelic Halo (9) | horns / halo |
| 0x200, 0x400 | Dr. Destructo (47), Spikeproof (67) | U (spike/lava immunity is the likely meaning) |
| 0x800 | Frozen (11, 56) | frozen, cannot move |
| 0x1000 | Curse (13) | cursed |
| 0x2000 | Duct Tape (21), Ban (31) | mouth taped |
| 0x4000 | Stinky (20, 33), Caffeinated (66) | smoke/stink particles |
| 0x8000 | Lucky (25), all food mods, Spikeproof, Balloon Immunity | shiny |
| 0x10000 | Infected (34) | zombie |
| 0x20000 | ON FIRE (32) | burning |
| 0x40000 | Haunted (82) | shadow follower |
| 0x80000 | Irradiated (88, 182) | radiation glow |
| 0x100000 | In The Spotlight (107) | spotlight |
| 0x200000, 0x400000 | pineapple stages (109-111) | pineapple skin / form |
| 0x800000 | Pineapple Magic (112-115) | pineapple aura |
| 0x1000000 | (not a mod) supporter | supporter |
| 0x2000000 | Super Pineapple Magic (186-189) | super pineapple aura |
| 0x4000000 | Balloon-Proof (197) | |
| 0x8000000 | Soaked (204) | |
| 0x10000000..0x80000000 | Neon Gum (205): one of four picked at random in `InitModBase` | neon colour |

Server-side consumers of the flags: `(flags & 0x1800) != 0` (frozen or cursed) blocks an action in
`GameClient.c` line 31707 (U which action); everything else is rendered by the client.

### 1.4 Playmod table (C, `PlayModDB::PlayModDB @ 007f2d70`)

Effect fields are deltas on the base values of 1.3: `speed`, `water`, `gravity`, `knockback`, `dmg` (punch
damage add), `punchRange`/`buildRange` (tiles), `fire` (fire damage multiplier add), `fx` (punch effect id),
`skin` (RGBA as stored), `sfx`. `prio` is the eviction priority (0x5e). Empty duration = lasts while the item
is worn (or until removed by code).
| id | name | dur s | prio | effect fields | flags | on message / off message |
|---|---|---|---|---|---|---|
| 1 | Cheerful Giver |  | 5 |  |  | You suddenly feel very generous! / Bah, humbug. |
| 2 | Feelin' Blue | 3600 | 5 | skin ff0000ff, sfx spray.wav, B5d |  | A `!blueberry`` slides down your throat! / The effects of the `!blueberry`` have worn off. |
| 3 | Ghost in the shell |  | 5 | skin ffffff64 | 0x1 | Your atoms are suddenly aware of quantum tunneling. / Your body stops shimmering and returns to normal. |
| 4 | Fists O' Fury |  | 5 | knockback +300 |  | Float like a butterfly, sting like a punch in the face. / Boxing time over. |
| 5 | Double Jump |  | 5 |  | 0x2 | You can jump in mid-air!  It's like flying, but less. / Gravity - it's the law. |
| 6 | High Jump |  | 5 | gravity -300 |  | You can fly!!  Well, you can jump higher than normal. / Gravity - it's the law. |
| 7 | Enhanced Digging |  | 5 | dmg +2 |  | You can smash bricks more quickly. / Smash time is over. |
| 8 | Devil Horns | 1800 | 5 | sfx wscream.wav, B5d | 0x40 | You little devil... / Off the naughty list! |
| 9 | Angelic Halo | 1800 | 5 | sfx piano_nice.wav, B5d | 0x80 | You have been good. / You're falling out of favor. |
| 10 | Fireproof |  | 5 | fire -0.5 |  | Fire walk with me! Fire does 50% damage. / Your feet are no longer safe. |
| 11 | Frozen | 20 | 2 | skin ff646464, sfx freeze.wav | 0x800 | Your body has turned to ice. You can't move! / You've thawed out. |
| 12 | Fireball | 1 | 1 | skin 0000ffff, sfx spell1.wav |  |  /  |
| 13 | Curse | 600 | 0 | skin 808080ff, sfx oracle.wav, B5c | 0x1000 | You've been cursed to (the world) `4hell``! / You are no longer bound to the netherworld, you're free to go. |
| 14 | Ninja Stealth |  | 5 | skin 64646496 |  | Silent, invisible, deadly. / You are less sneaky now. |
| 15 | Floating! | 2 | 4 | gravity -1030, sfx balloon.wav, B5d |  | Whoooooooaaaaaaaa... / Gravity - it's the law. |
| 16 | Eye Beam |  | 5 | dmg -1, punchRange +1, fx 1 |  | Blast blocks from farther away! But weaker than punch. / Your vision is normal. |
| 17 | Cupid's Firepower |  | 5 | knockback -500, dmg -1, punchRange +1, fx 2 |  | Blast blocks from farther away!  Weaker damage than punch though. / You are disarmed. |
| 18 | Muddy | 3 | 5 | speed -60, gravity +300, skin 22364aff, sfx splat.wav, B5d |  | You've been splattered with mud! / Clean again! |
| 19 | Valentine | 3600 | 4 | skin 9696ffff, sfx choir.wav, B5d |  | You are somebody's valentine! / Yuck! |
| 20 | Stinky | 300 | 5 | sfx spray.wav, B5d | 0x4000 | You really really smell. / The air clears. |
| 21 | Duct Tape | 600 | 0 | sfx already_used.wav, B5c | 0x2000 | Duct tape has covered your mouth! / Duct tape removed.  OUCH! |
| 22 | Armed And Dangerous |  | 5 | fx 3 |  | You shoot bullets instead of punching! / You are disarmed. |
| 23 | Speedy |  | 5 | speed +60 |  | You can move faster! / You are slow again. |
| 24 | Bunnyesque |  | 5 | skin fefefeff |  | You are very pale and fuzzy. / You are human again! |
| 25 | Lucky! | 1800 | 1 | sfx secret.wav | 0x8000 | You're luckier than before! / Your luck has worn off. |
| 26 | Envious | 900 | 5 | skin 60ff60ff, sfx eat.wav, B5d |  | It ain't easy being you. / Healthy color restored. |
| 27 | Black Magic |  | 5 | speed -150, gravity +1000, knockback -100, dmg -5, punchRange -1, skin 78ffffff, sfx oracle.wav |  | Ye art accursed by evil magicks. / Thine curse be lifted! |
| 28 | Bow & Arrow |  | 5 | fx 4 |  | You fire arrows instead of punching! / You are disarmed. |
| 29 | Doctor Repulsion | 86400 | 5 | sfx eat.wav, B5d |  | Doctors won't come near you! / You no longer repel doctors. |
| 30 | Iron MMMFF |  | 5 | sfx gate_close.wav |  | You can't speak through an Iron Mask. / Ahh, sweet oxygen! |
| 31 | Ban | 30 | 0 | sfx gate_close.wav | 0x2000 | Reality flickers as you begin to wake up. / You are no longer banned.  Now be good! |
| 32 | ON FIRE!!! | 5 | 4 | speed +120, skin 0014ffff, sfx burn.wav, B5d | 0x20000 | You are burning up! / The fire's out. |
| 33 | Stinky |  | 5 |  | 0x4000 | You really really smell. / The air clears. |
| 34 | Infected | 35 | 3 | speed -75, gravity +600, dmg -1, punchRange -1, skin 28aa28ff, sfx skel.wav, B5d | 0x10000 | You've been infected by the g-Virus. Punch others to infect them, too!  Braiiiins... / You've been cured. |
| 35 | Armed And Dangerous |  | 5 | fx 5 |  | Blast those zombies! / You are disarmed. |
| 36 | g-Virus Immunity | 3600 | 3 | sfx eat.wav |  | You are now immune to zombie bites!  Temporarily... / Your immunity is gone. |
| 37 | Otherworldly |  | 5 | skin dcd6c4ff |  | You're out of this world! / You are human again! |
| 38 | A Little Fishy |  | 5 | speed -150, water +120, sfx splash.wav |  | Swim faster, walk slower! / You are a land mammal. |
| 39 | Strong Bones | 7200 | 5 | sfx eat.wav, B5d |  | Your bones are nigh unbreakable. / You can feel your bones softening. |
| 40 | Egged! | 180 | 5 | skin 00ffffff, B5d |  | You have egg on your face. / You washed your face! |
| 41 | Putt Putt Putt |  | 5 | speed -100 |  | Tractors are not speedy. / You can walk faster than that thing! |
| 42 | Dragonborn |  | 5 | knockback +300, dmg +2, fx 6 |  | You command a mighty (small) dragon! / Your dragon has abandoned you. |
| 43 | Frankenpunch |  | 5 | knockback +300, fx 7 |  | It's ALLLIVVVEE!! / It's dead. |
| 44 | Death To Blocks! |  | 5 | dmg +2, fx 8 |  | You can vaporize bricks more quickly. / Smash time is over. |
| 45 | Red Bones |  | 5 | skin 3535e5ff, sfx skel.wav |  | Your bones, and all the stuff stuck to them, are red! / Normal bones restored. |
| 46 | Saucy! | 180 | 5 | skin 3535e5ff, B5d |  | You are a saucy person. / You got cleaned up. |
| 47 | Dr. Destructo! |  | 5 | speed +120, dmg -6, fire -0.5, punchRange +6, fx 8, skin 90f4f4ff | 0x602 | You are a terrible villain. / You're a hero again! |
| 48 | Armed And Dangerous |  | 5 | fx 9 |  | You shoot bullets instead of punching! / You are disarmed. |
| 49 | Transylvanian Accent |  | 5 | skin dcffdcff |  | You don't vant to pronounce w's. / Your teeth have shrunk. |
| 50 | Focused Eyes |  | 5 | fx 10 |  | Give people the evil eye. / Your vision is normal. |
| 51 | Mark of Growganoth |  | 5 |  | 0x10 | You've got quite a pokerface. / Your face is back! |
| 52 | Flaming Hot |  | 5 | fx 6 |  | Your pet has a fiery temper! / Your pet has fled. |
| 53 | Recovering | 14400 | 1 |  |  | You are recovering from surgery. /   |
| 54 | Malpractice | 3600 | 1 |  |  | You are not allowed to perform surgery for a while! / You've paid your debt to society! |
| 55 | Recently Name-Changed | 2592000 | 0 |  |  | You're stuck with this name for a while! / You can change your name again. |
| 56 | Frozen | 2 | 5 | skin ff646464, sfx freeze.wav | 0x800 | Your body has turned to ice. You can't move! / You've thawed out. |
| 57 | Dragonborn |  | 5 | knockback +300, dmg +2, fx 11 |  | You command a mighty (cool) dragon! / Your dragon has abandoned you. |
| 58 | Space Commander |  | 5 | fx 12 |  | You command a starship! / Your fleet has abandoned you. |
| 59 | Icy Flesh |  | 5 | skin ffffebff |  | You are cold as ice. / You're warming up! |
| 60 | Food: Extra XP | 1800 | 2 | sfx eat.wav | 0x8000 | 25% chance of double XP for all actions. / Your stomach's rumbling. |
| 61 | Black Lightning |  | 5 | dmg +2, fx 13 |  | You shoot dark lightning! / You are boring again. |
| 62 | Rainbows! |  | 5 | dmg +2, fx 14 |  | Your friend shoots rainbows! / You are lonely. |
| 63 | Fishy |  | 5 | dmg -1, punchRange +1, fx 15 |  | You're holding a dead fish. / You're making better life choices now. |
| 64 | Dragonborn |  | 5 | knockback +300, dmg +2, fx 16 |  | You command a mighty (happenin') dragon! / Your dragon has abandoned you. |
| 65 | Minty | 900 | 5 | skin 3fff50ff, sfx eat.wav, B5d |  | Ya'll are feelin' minty, sugah. / Healthy color restored. |
| 66 | Caffeinated | 5 | 4 | speed +120, sfx burn.wav, B5d | 0x4000 | You are full of caffeine! / Ugh, caffeine crash. |
| 67 | Spikeproof | 5 | 4 | sfx eat.wav, B5d | 0x8600 | You are briefly immune to spikes and lava! / You feel vulnerable again. |
| 68 | Squirt Gun |  | 5 | dmg -1, punchRange +1, fx 17 |  | Squirt blocks from farther away! But weaker than punching. / You're out of water! |
| 69 | Musical |  | 5 | fx 18 |  | You're too busy rocking to punch anybody! / The music has stopped. |
| 70 | Flamethrowin' |  | 5 | dmg +12, punchRange +1, fx 19 |  | You can torch stuff at the cost of 1 Fuel Pack per shot! / You're disarmed. |
| 71 | Legendary! |  | 5 | speed +60, knockback +300, dmg +2, punchRange +1, fx 20 | 0x2 | You are piloting a legendary robot suit. / You feel naked. |
| 72 | Legendary! |  | 5 | knockback +300, dmg +2, punchRange +1, fx 21 |  | You should be very very nice to your pet. / You feel lonely. |
| 73 | Fistful Of Thunder |  | 5 | fx 22 |  | You electrocute things. / The tingling sensation is gone. |
| 74 | Drakeborn |  | 5 | fx 23 |  | You command a mighty (violent) dragon! / Your dragon has abandoned you. |
| 75 | Ring of Force |  | 5 | knockback +300, dmg +2, fx 24 |  | Your punches are imbued with force! / If you liked this mod, you should've put a ring on it. |
| 76 | The One Ring |  | 5 |  | 0x4 | No one will take your precious! / I guess someone took your precious. |
| 77 | Icy Pet |  | 5 | fx 25 |  | Your little friend blasts ice beams. / Your friend has flown the coop. |
| 78 | Fiery Pet |  | 5 | fx 26 |  | You have a pet that spits fire. / Your pet has left you. |
| 79 | Chaos |  | 5 | dmg +2, fx 27 |  | You can launch deadly chaos! / Back to punching. |
| 80 | Slasher |  | 5 | fx 29 |  | You slice and dice! / Back to punching. |
| 81 | Claws |  | 5 | fx 30 |  | You slice and dice! / Back to punching. |
| 82 | Haunted | 300 | 5 |  | 0x40000 | Something is lurking in the shadows... / Everything's back to normal! |
| 83 | Dragondead |  | 5 | knockback +300, dmg +2, fx 6 |  | You command a mighty (expired) dragon! / Your dragon has abandoned you. |
| 84 | Super Special Cultist |  | 5 | speed -150, gravity +1000, skin 808080ff | 0x10 | You are slow and creepy. / You are back to normal! |
| 85 | Cosmic Pal |  | 5 | fx 31 |  | Your pet is like, way cosmic, man. / Back to punching. |
| 86 | Xenonite |  | 1 |  |  |  /  |
| 87 | Geiger Counting |  | 5 |  |  | You are detecting radiation... / Geiger Counter removed. |
| 88 | Irradiated | 1800 | 2 |  | 0x80000 | You are aglow with radiation! / You have recovered. |
| 89 | In Surgery | 3600 | 2 |  |  |  /  |
| 90 | Dragonborn |  | 5 | knockback +300, dmg +2, fx 32 |  | You command a mighty (dark) dragon! / Your dragon has abandoned you. |
| 91 | Mystical Ice |  | 5 | dmg +2, fx 33 |  | You can spew icy blasts. / Your icy power is revoked. |
| 92 | Tank Driver |  | 5 | speed +60, fx 34 |  | You're driving a tank! / Back on foot. |
| 93 | Laserbeast |  | 5 | fx 12 |  | Your pet shoots lasers! / You abandoned your pet. |
| 94 | Cool |  | 5 | punchRange +1, fx 35 |  | You're in danger of losing a finger. / You got through with all digits intact! |
| 95 | Charging Geiger Counter |  | 2 |  |  | Your Geiger Counter is charging... / Geiger Counter is no longer charging! |
| 96 | Heavenly |  | 5 | punchRange +1, fx 36 |  | You wield the fury of the heavens. / Back to punching. |
| 97 | Hammer Time |  | 5 | dmg +2, fx 37 |  | It's hammer time. / You can now touch this. |
| 98 | Dragonborn With A Silver Spoon |  | 5 | dmg +2, punchRange +1, fx 38 |  | You command a mighty (valuable) dragon! / Your dragon has abandoned you. |
| 99 | Burning Eyes |  | 5 | punchRange +1, fx 39 |  | Your eyes are quite warm. / Everything looks so much cooler! |
| 100 | Lightning Shield |  | 5 | fx 40 |  | Electricity swirls around you. / At least your hair is relaxing now. |
| 101 | Summoned Genie |  | 5 | knockback +300, fx 7 |  | Your wish is his command! / Back to the lamp. |
| 102 | Marshmallow Strike |  | 5 | knockback +300, fx 41 |  | Your pet is highly aggressive! / Punch for yourself. |
| 103 | Egg Hunting |  | 2 |  |  | You are seeking Easter Eggs... /  |
| 104 | Searching Easter Basket |  | 2 |  |  | You are searching your basket for the egg you found... /  |
| 105 | Flame Scythe |  | 5 | dmg +2, fx 42 |  | You shoot burning lightning! / Cool it, dude. |
| 106 | Legendary Swordmaster |  | 5 | knockback +300, dmg +2, punchRange +1, fx 43 |  | None can stand against you! / Maybe you should sit down. |
| 107 | In The Spotlight |  | 5 |  | 0x100000 | All eyes are on you! / Back to anonymity. |
| 108 | Electric Arrows |  | 5 | punchRange +1, fx 44 |  | You have shocking arrows. / Back to punching. |
| 109 | Full of Pineapples |  | 2 |  | 0x400000 | You sure like pineapples! /  |
| 110 | Turning into a Pineapple |  | 2 |  | 0x200000 | You are turning pineapplese, I really think so. /  |
| 111 | Pineapple Form |  | 2 |  | 0x600000 | You can't eat another bite of pineapple! /  |
| 112 | Pineapple Magic | 1200 | 1 |  | 0x800000 | You shimmer with Pineapple Magic! /  |
| 113 | Double Pineapple Magic | 1200 | 1 |  | 0x800000 | You shimmer with Double Pineapple Magic! /  |
| 114 | Triple Pineapple Magic | 1200 | 1 |  | 0x800000 | You shimmer with Triple Pineapple Magic! /  |
| 115 | Ultimate Pineapple Magic | 1200 | 1 |  | 0x800000 | You shimmer with ULTIMATE Pineapple Magic! /  |
| 116 | Pineapple Power |  | 5 | fx 45 |  | You shoot pineapples. /  |
| 117 | Demonic Force |  | 5 | dmg +2, punchRange +1, fx 46 |  | You may be possessed. / Out, unclean thing! |
| 118 | Lightning Spear |  | 5 | fx 47 |  | You have a mythical spear! /  |
| 119 | Poseidon's Power |  | 5 | punchRange +1, fx 49 |  | You have a mythical trident! /  |
| 120 | Fiery Pet |  | 5 | dmg +2, punchRange +1, fx 26 |  | You have a pet that spits fire. / Your pet has left you. |
| 121 | Wizardly Force |  | 5 | knockback +300, fx 50 |  | You have a staff that simulates legendary power! / That's enough of that. |
| 122 | Fighting Dirty |  | 5 | fx 51 |  | Your weapon fires high-velocity armor-piercing dirt. / What a silly weapon. |
| 123 | Soccer Skills |  | 5 | speed +60, fx 52 |  | You have a soccer ball! / You're taking your ball and going home. |
| 124 | Pigskin Pro |  | 5 | knockback +100, fx 53 |  | Tossin' the ol' pigskin. / You're taking your ball and going home. |
| 125 | Ball n' Glove |  | 5 | knockback +100, fx 54 |  | Let's play catch! / You're taking your ball and going home. |
| 126 | Ballin' |  | 5 | knockback +100, fx 55 |  | Take it to the hoop! / You're taking your ball and going home. |
| 127 | Tennis Ace |  | 5 | knockback +100, fx 53 |  | Somebody's gonna get served. / You're taking your ball and going home. |
| 128 | Flames of Ajanti |  | 5 | dmg +2, fx 56 |  | You are armed with deadly flame magic. /  |
| 129 | Dig, Dug. |  | 5 | dmg -4, fx 29 |  | Dirt, beware! /  |
| 130 | Slightly Damp |  | 5 | water +120, fire -0.5, skin ff9340ff |  | You are keeping your cool. / It's getting hot in here! |
| 131 | Howlin' Mad | 600 | 1 |  |  | You are one with the pack. / Your Wolf Whistle crumbles to dust. |
| 132 | Victory Howl | 10 | 1 |  |  |  /  |
| 133 | Fire Hose |  | 5 | knockback +300, punchRange +1, fx 57 |  | Where does the water come from? / Guess you finally ran out of water. |
| 134 | Devouring Souls |  | 5 | knockback -500, dmg -1, punchRange +1, fx 58 |  | Suck the souls of innocent blocks! / You are disarmed. |
| 135 | Pet Slime |  | 5 | dmg +2, fx 59 |  | Your pet spits corrosive slime! / You feel empty inside. |
| 136 | Icy Axe |  | 5 | dmg +2, fx 60 |  | Brrr!! / You warmed up. |
| 137 | Cold As Ice |  | 5 | fx 61 |  | A snowman seems to be following you. / He melted away! |
| 138 | T-Shirt Cannon |  | 5 | punchRange +1, fx 62 |  | Spread the love! /  |
| 139 | Party Blaster |  | 5 | knockback +300, fx 64 |  | Party on! / Party off! |
| 140 | Dark Cult |  | 5 | skin 64646496 | 0x10 | Welcome to the cult! / Wait, you can't leave the cult! |
| 141 | Snake Mastery |  | 5 | dmg +2, fx 65 |  | Hssss!! / Boo!! |
| 142 | Lucky Dragon |  | 5 | fx 6 |  | You command a mighty (lucky) dragon! / Your dragon has abandoned you. |
| 143 | A Little Fishy |  | 5 | speed -100, water +120, sfx splash.wav |  | Swim faster, walk slower! / You are a land mammal. |
| 144 | Sharing Flowers |  | 5 | knockback -500, dmg -1, punchRange +1, fx 66 |  | Toss flowers to your friends! / You are disarmed. |
| 145 | Carrying a Torch |  | 5 |  |  | I'm attacking the darkness! / My torch went out. |
| 146 | Candy Blast |  | 5 | fx 67 |  | My pal is stuffed with candy! / All outta candy. |
| 147 | Pickin' N' Climbin' |  | 5 | dmg +2, fx 29 |  | You slice and dice! And climb! / Back to punching. |
| 148 | Brainpower |  | 5 | punchRange +1, fx 31 |  | I'm thinking very hard! / Duh!?! |
| 149 | Flame On! |  | 5 | punchRange +1, fx 6 |  | You're fired! / You're cooling off. |
| 150 | Too Many Locks! |  | 5 | dmg +2, fx 68 |  | Clearly you have too many world locks. / I guess you ran out! |
| 151 | Hunting Ghosts |  | 5 | punchRange +2, fx 69 |  | You fire Neutron Beams (requires Neutron Pack to work). / You're afraid of a ghost. |
| 152 | Slimed! | 6 | 4 | speed -150, gravity +1000, skin c4e772ff, B5d |  | You're covered in ectoplasm! / You got cleaned up. |
| 153 | Demon Control |  | 5 | knockback +300, fx 41 |  | Your pet is highly aggressive! / Punch for yourself. |
| 154 | Spray Tan | 60 | 5 | skin 2497faff, sfx spray.wav, B5d |  | You are orange. / The spray tan wore off. |
| 155 | Precision Tool |  | 5 | knockback -300, dmg -4, punchRange -1, fx 29 |  | This tool must be used with care. / Go nuts! |
| 156 | Slashing Claws |  | 5 | fx 70 |  | Your pet is dangerously violent. / Bye! |
| 157 | Throwing Spear |  | 5 | punchRange +1, fx 53 |  | You got a spear, so toss it. / Enough of that. |
| 158 | Flaming Arrows |  | 5 | punchRange +1, fx 4 |  | You fire flaming arrows! / You are disarmed. |
| 159 | Deadly |  | 5 | knockback +150, dmg +2, fx 29 |  | You wield the blade of death. / Back to punching. |
| 160 | Wheelin' n' Dealin' |  | 5 | knockback +150, dmg +2, fx 53 |  | I guess.. you throw it? / Enough of that. |
| 161 | Bringing Joy |  | 5 | speed +120 |  |  /  |
| 162 | Yo! |  | 5 | punchRange +1, fx 53 |  | Yo! / No. |
| 163 | Mmm, Baguette! |  | 5 | fx 71 |  | Feed the birds! / Starve the birds! |
| 164 | Shocking Pet |  | 5 | fx 12 |  | Your pet spits electricity! / Let's just put that away. |
| 165 | Brain Enhanced | 1800 | 5 | sfx lb_sfx2.wav |  | Your brain has been enhanced! / You're getting dumber by the second. |
| 166 | Shelly |  | 5 | fx 11 |  | A water spirit protects you! / Unspirited. |
| 167 | Gem Bonus | 1800 | 5 | sfx gulp.wav |  | Chance of bonus gems from breaking blocks! / Just regular old gems. |
| 168 | Dishonorable | 1800 | 2 | sfx gong.wav |  | You quit or disconnected during a tournament match. / Back to battling! |
| 169 | Challenge of Fenrir | 180 | 1 |  |  | You have 3 minutes to find the Treasures of Valhowla! / Your challenge is over. |
| 170 | Rainin' Skulls |  | 5 | punchRange +1, fx 72 |  | You're lobbing skulls at people! / That was pretty antisocial. |
| 171 | g-Virus Immunity | 300 | 4 |  |  | You're temporarily immune to the g-Virus (except direct injection)! / You are vulnerable again. |
| 172 | Pumpkin Smashing |  | 5 | punchRange +1, fx 73 |  | You shoot bullets instead of punching! / You are disarmed. |
| 173 | Knife Crazy |  | 5 | fx 60 |  | Time to toss some blades. / The world is now a safer place. |
| 174 | Dragoscarf |  | 5 |  |  | This dragon's got your back! / Your neck feels empty. |
| 175 | Food: Fishing Gems | 1800 | 2 |  | 0x8000 | Gain 1 gem per 5lbs of fish caught! / Your stomach's rumbling. |
| 176 | Food: Tree Growth | 1800 | 2 |  | 0x8000 | Trees you plant grow 5% faster! / Your stomach's rumbling. |
| 177 | Food: Surgery XP | 1800 | 2 |  | 0x8000 | Gain 30% more XP from Surgery! / Your stomach's rumbling. |
| 178 | Food: Superhero Gems | 1800 | 2 |  | 0x8000 | Get 50 gems from every Villain you defeat. / Your stomach's rumbling. |
| 179 | Food: Fishing XP | 1800 | 2 |  | 0x8000 | Get 30% more XP from Fishing. / Your stomach's rumbling. |
| 180 | Food: Breaking Gems | 1800 | 2 |  | 0x8000 | 10% chance of a gem when you break a block. / Your stomach's rumbling. |
| 181 | Food: Fishing Skill | 1800 | 2 |  | 0x8000 | Catch 5% larger fish! / Your stomach's rumbling. |
| 182 | Irradiated |  | 5 |  | 0x80000 | You are aglow with radiation! / You have recovered. |
| 183 | Confetti |  | 5 | fx 74 |  | You're bringing the party whether they like it or not! / Party's over. |
| 184 | Food: Pet Gems | 1800 | 2 |  | 0x8000 | Get 50 Gems for beating a Pet Trainer. / Your stomach's rumbling. |
| 185 | Energized Horn |  | 5 | buildRange 0, fx 75 |  | You shoot lightning from your horn(s)! / Tired of tooting your own horn? |
| 186 | Super Pineapple Magic | 1200 | 1 |  | 0x2000000 | You shimmer with Super Pineapple Magic! /  |
| 187 | Double Super Pineapple Magic | 1200 | 1 |  | 0x2000000 | You shimmer with Double Super Pineapple Magic! /  |
| 188 | Triple Super Pineapple Magic | 1200 | 1 |  | 0x2000000 | You shimmer with Triple Super Pineapple Magic! /  |
| 189 | Ultimate Super Pineapple Magic | 1200 | 1 |  | 0x2000000 | You shimmer with ULTIMATE Super Pineapple Magic! /  |
| 190 | Food: Consumable XP | 1800 | 2 |  | 0x8000 | Get triple XP for using consumables. / Your stomach's rumbling. |
| 191 | Whipped Up |  | 5 | punchRange +1, fx 76 |  | Whip it good! / Cool it with that whip. |
| 192 | Blushing Red | 1800 | 5 | skin 3232ffff, sfx spray.wav, B5d |  | `4Cherry`` red lips! / The effects of the `4cherry`` have worn off. |
| 193 | Lightning Trails |  | 5 | speed +0.01 |  | You trail lightning as you run! / No more static cling. |
| 194 | Burning Hands |  | 5 | dmg +2, fx 77 |  | Your hands are quite warm. / Everything feels so much cooler! |
| 195 | Dripping Wet! | 600 | 1 |  |  | You've been hit, you're too wet to throw balloons. / All dry, go nuts. |
| 196 | Been hit! | 600 | 1 |  |  | The stains of the enemy afflict you. / Color gone, watch your back, you're vulnerable again. |
| 197 | Balloon-Proof | 600 | 5 |  | 0x4000000 | Balloon repellent applied. / Balloon repellent wore off. |
| 198 | Balloon Repellent Cool Down | 30 | 5 |  |  |  /  |
| 199 | Balloon Immunity | 5 | 5 |  | 0x8000 | Balloons can't hit you but you can't throw them either. / You can now throw balloons and be hit by them too. |
| 200 | I'm On A Shark! |  | 5 | water +120, sfx splash.wav |  | Swim faster! / No shark for you. |
| 201 | Diggin' It |  | 5 | dmg +2, fx 29 |  | It's all mine! / I can't dig it anymore. |
| 202 | Balloon Slinger! |  | 5 | punchRange +1, fx 78 |  | Fling those balloons extra far! / Now you have to throw with your puny arms! |
| 203 | Calm nerves. | 60 | 5 |  |  | Steady hands of a surgeon. / Butterfingers again. |
| 204 | Soaked! | 30 | 5 |  | 0x8000000 | You have been soaked by a powerful jet of water. / All dry now. |
| 205 | Neon Gum! | 5 | 5 | speed +60 |  | Dazzle your friends as super funky neon lines course across your skin. / Party's over. |

### 1.5 Item → playmod mapping (C, `ItemInfoManager::HackInSpecialProperties @ 007719f0`)

Item ids and names are those of the reference `item_definitions.txt`; **verify each id against the 5.63
`items.dat` before use** (ids below 5300 are generally stable, but that is an assumption, I). Later assignments
override earlier ones (items 4844/4846/4848 end as 195, not 196). Mods with no granting item in this table
(3, 109-111, 179, 196, 198, 199, 204) are applied by code only.
| playmod | granting items (id name; `[TYPE]` = not clothing) |
|---|---|
| 1 Cheerful Giver | 240 Sack O' Joy |
| 2 Feelin' Blue | 196 Blueberry `[CONSUMABLE]` |
| 4 Fists O' Fury | 96 Just One Boxing Glove, 802 Red Growsaber, 804 Black Growsaber, 806 Green Growsaber, 808 Blue Growsaber, 810 Flamesaber, 812 Double Growsaber, 1330 Caveman Club |
| 5 Double Jump | 156 Fairy Wings, 350 Heroman Cape, 362 Angel Wings, 678 Crimson Eagle Wings, 736 Play Wings, 818 Ripper Wings, 820 Seil's Magic Orbs, 1166 Vampire Cape, 1206 Devil Wings, 1460 Golden Angel Wings, 1550 Bubble Wings, 1574 Parrot Wings, 1672 Rainbow Wings, 1674 Phoenix Wings, 1738 Crystal Cape, 1784 Legendary Wings, 1824 Autumn Wings, 1934 Orbs Of Elixir, 1936 Blazing Electro Wings, 1938 Diamond Wings, 1958 Genuine Rings, 1970 Nightmare Devil Wings, 2158 Super Cape - Red, 2160 Super Cape - Blue, 2162 Super Cape - Green, 2164 Super Cape - Purple, 2166 Super Cape - Black, 2168 Super Cape - Gold, 2254 Red Crystal Wings, 2256 Blue Crystal Wings, 2258 Green Crystal Wings, 2260 Purple Crystal Wings, 2262 Golden Crystal Wings, 2264 Aqua Crystal Wings, 2390 Teeny Angel Wings, 2392 Teeny Golden Wings, 2438 Super Cape - Emerald, 2538 Super Cape - Pink, 2642 Cape of Shadows, 2722 Golden Aura, 2778 Super Cape - Pineapple, 3104 Flaming Cape, 3112 Inside-Out Vampire Cape, 3114 Black Aura, 3120 Teeny Devil Wings, 3134 Wolf Spirit, 3144 Cosmic Cape, 3308 Da Vinci Wings, 3442 Riding Bumblebee, 3512 Saturday Wings, 3858 Super Cape - Autumn, 4184 Riding Raven, 4412 Pegasus, 4414 Golden Pegasus, 4534 Golden Razor Wings, 4628 Kudo's Carriage, 4970 Pink Aura, 4972 Blue Aura, 4986 Inside-Out Devil Wings |
| 6 High Jump | 160 Jetpack, 1140 Astronaut Pack, 1762 Soda Jetpack, 2050 Rocket Pack, 4880 Super Squirt Gun Jetpack, 4946 Super Squirt Gun Jetpack Pants |
| 7 Enhanced Digging | 98 Pickaxe, 734 Cybernetic Arm, 1438 Golden Pickaxe, 1708 Explorer's Shovel, 1836 Diamond Flashaxe |
| 8 Devil Horns | 126 Devil Horns `[CONSUMABLE]`, 1964 Devilfruit `[CONSUMABLE]` |
| 9 Angelic Halo | 128 Golden Halo `[CONSUMABLE]` |
| 10 Fireproof | 250 Asbestos Boots, 2216 Edvoid's Fire-Nado, 3052 Firefighter Boots, 4646 Hazmat Boots, 4812 Zinc |
| 11 Frozen | 274 Freeze Wand `[CONSUMABLE]` |
| 12 Fireball | 276 Fire Wand `[CONSUMABLE]` |
| 13 Curse | 278 Curse Wand `[CONSUMABLE]` |
| 14 Ninja Stealth | 290 Ninja Mask |
| 15 Floating! | 338 Das Red Balloon `[CONSUMABLE]`, 1772 Bubble Gum `[CONSUMABLE]` |
| 16 Eye Beam | 138 Cyclopean Visor, 2976 Cybernetic Eye |
| 17 Cupid's Firepower | 366 Heartbow, 1464 Golden Heartbow |
| 18 Muddy | 368 Mud Glob `[CONSUMABLE]` |
| 19 Valentine | 384 Valentine `[CONSUMABLE]` |
| 20 Stinky | 388 Perfume `[CONSUMABLE]`, 614 Rotten Egg `[CONSUMABLE]`, 4602 Onion `[CONSUMABLE]` |
| 21 Duct Tape | 408 Duct Tape `[CONSUMABLE]` |
| 22 Armed And Dangerous | 472 Tommygun |
| 23 Speedy | 496 Air Robinsons, 592 Tiny Horsie, 760 Pleiadian Star Ship, 766 Little Red Corvette, 1012 Stick Horse, 1018 Tiny Appaloosa, 1176 Aimster's Nightmare, 1178 Skeletal Horsie, 1272 Ambulance, 1274 Edison Zoomster, 1320 Riding Raptor, 1496 Rushboard, 1582 Pink Cadillac, 1740 StarBoard, 1758 Growboard, 1822 Golden Air Robinsons, 1940 Diamond Rocket Shoes, 1950 Growley Motorcycle, 1978 Avenie Golden Horse, 2048 Riding Comet, 2064 Riding Meteor, 2214 Ice Horse, 2230 Snowmobile, 2384 Love Bug, 2394 Golden Love Bug, 2402 Irish Sport Horsie, 2574 Ride'O'Gold, 2868 White Fury, 2974 Red Bicycle, 2984 Riding War Wolf, 3068 Fire Truck, 3074 Floating Leaf, 3118 Riding Demon Dog, 3230 Toboggan, 3250 Riding Winter Wolf, 3650 Riding Silkworm - Red, 3652 Riding Silkworm - Green, 3654 Riding Silkworm - Blue, 3656 Riding Silkworm - Black, 3658 Riding Silkworm - White, 3660 Riding Silkworm - Grey, 3662 Riding Silkworm - Purple, 3664 Riding Silkworm - Yellow, 3666 Riding Silkworm - Aqua, 3696 Riding Phoenix, 3788 Riding Broomstick, 3894 Harvest Robinsons, 4112 Blue Riding Raptor, 4114 Brown Riding Raptor, 4116 Red Riding Raptor, 4118 Golden Riding Raptor, 4152 Apocalypse Steed, 4168 Demon Chariot, 4536 Cosmic Sky Horse, 4662 Riding Fiesta Burrito, 4714 Minecart, 4948 Solar Chariot, 4990 Skateboard, 5012 Flaming Horsie, 5018 Riding Chicken, 5210 El Pollo Diablo |
| 24 Bunnyesque | 504 Bunny Mask, 1764 Dominatus Moderateus |
| 25 Lucky! | 528 Lucky Clover `[CONSUMABLE]`, 750 Rabbit's Foot `[CONSUMABLE]`, 1056 Songpyeon `[CONSUMABLE]` |
| 26 Envious | 540 Green Beer `[CONSUMABLE]`, 4672 Avocado `[CONSUMABLE]` |
| 27 Black Magic | 590 Cursed Wizard Hat |
| 28 Bow & Arrow | 594 Elvish Longbow |
| 29 Doctor Repulsion | 676 Apple `[CONSUMABLE]`, 2002 Golden Apple `[CONSUMABLE]` |
| 30 Iron MMMFF | 692 Iron Mask |
| 31 Ban | 732 Ban Wand `[CONSUMABLE]` |
| 32 ON FIRE!!! | 712 Habanero Pepper `[CONSUMABLE]`, 960 Habanero Cheese Bread `[CONSUMABLE]`, 4258 Wasabi Peas `[CONSUMABLE]` |
| 33 Stinky | 724 Stinky Bucket |
| 34 Infected | 764 g-Virus `[CONSUMABLE]` |
| 35 Armed And Dangerous | 768 Sawed-Off Shotgun |
| 36 g-Virus Immunity | 782 Antidote `[CONSUMABLE]` |
| 37 Otherworldly | 800 Zeta Reticulant Mask |
| 38 A Little Fishy | 844 Swim Fins |
| 39 Strong Bones | 868 Milk `[CONSUMABLE]` |
| 40 Egged! | 874 Egg `[CONSUMABLE]` |
| 41 Putt Putt Putt | 898 Dear John Tractor, 1830 Harvester, 1966 Harvester Of Sorrows |
| 42 Dragonborn | 900 Dragon Hand |
| 43 Frankenpunch | 910 Reanimator Remote, 1250 Bride Of Reanimator Remote, 4332 Living Dead Remote |
| 44 Death To Blocks! | 930 Death Ray |
| 45 Red Bones | 936 Red Bones |
| 46 Saucy! | 962 Tomato `[CONSUMABLE]` |
| 47 Dr. Destructo! | 1010 Destructo Ray |
| 48 Armed And Dangerous | 1016 Six Shooter |
| 49 Transylvanian Accent | 1170 Vampire Fangs |
| 50 Focused Eyes | 1204 Focused Eyes |
| 51 Mark of Growganoth | 1216 Cultist Hood, 3774 No-Face |
| 52 Flaming Hot | 1228 Green Dragon Mask, 4664 Hotpants, 5002 Playful Fire Sprite, 5004 Playful Wind Sprite, 5006 Playful Wood Sprite, 5008 Playful Water Sprite |
| 53 Recovering | 1270 Surgical Stitches `[COMPONENT]` |
| 54 Malpractice | 1260 Surgical Scalpel `[COMPONENT]` |
| 55 Recently Name-Changed | 1280 Birth Certificate `[CONSUMABLE]` |
| 56 Frozen | 1368 Snowball `[CONSUMABLE]` |
| 57 Dragonborn | 1378 Ice Dragon Hand |
| 58 Space Commander | 1440 Evil Space Helmet |
| 59 Icy Flesh | 1444 Frosty Hair |
| 60 Food: Extra XP | 1474 Eggs Benedict `[CONSUMABLE]` |
| 61 Black Lightning | 1484 Atomic Shadow Scythe |
| 62 Rainbows! | 1512 Pet Leprechaun, 1648 Unicorn Garland |
| 63 Fishy | 1542 Battle Trout |
| 64 Dragonborn | 1576 Fiesta Dragon |
| 65 Minty | 1602 Mint Julep `[CONSUMABLE]` |
| 66 Caffeinated | 1634 Coffee `[CONSUMABLE]` |
| 67 Spikeproof | 1662 Spike Juice `[CONSUMABLE]` |
| 68 Squirt Gun | 1676 Squirt Gun |
| 69 Musical | 1710 Keytar, 1712 Bass Guitar, 1714 Tambourine, 4644 Saxamaphone |
| 70 Flamethrowin' | 1748 Flamethrower |
| 71 Legendary! | 1780 Legendbot-009 |
| 72 Legendary! | 1782 Dragon of Legend |
| 73 Fistful Of Thunder | 1804 Zeus' Lightning Bolt |
| 74 Drakeborn | 1868 Violet Protodrake Leash |
| 75 Ring of Force | 1874 Ring Of Force |
| 76 The One Ring | 1904 The One Ring |
| 77 Icy Pet | 1946 Ice Calf Leash, 2800 Penguin Leash |
| 78 Fiery Pet | 1952 Owlbeard, 1974 Nightmare Magnifying Glass |
| 79 Chaos | 1956 Chaos Cursed Wand |
| 80 Slasher | 2636 Rapier, 2908 Carrot Sword, 3070 Fire Ax, 3108 Chainsaw Hand, 3160 Sword And Shield, 3162 Twin Swords, 3466 Sushi Knife |
| 81 Claws | 1980 Claw Glove, 4688 Xenoid Claws |
| 82 Haunted | 1988 Doppelganger Potion `[CONSUMABLE]` |
| 83 Dragondead | 1998 Skeletal Dragon Claw |
| 84 Super Special Cultist | 2030 Special Cultist Hood |
| 85 Cosmic Pal | 2066 Cosmic Unicorn Bracelet, 4150 Eye Of Growganoth |
| 86 Xenonite | 2072 Xenonite Crystal `[XENONITE]` |
| 87 Geiger Counting | 2204 Geiger Counter |
| 88 Irradiated | 2206 Radioactive Chemical `[COMPONENT]` |
| 89 In Surgery | 1268 Surgical Splint `[COMPONENT]` |
| 90 Dragonborn | 2212 Black Crystal Dragon |
| 91 Mystical Ice | 2218 Mighty Snow Rod |
| 92 Tank Driver | 2220 Tiny Tank |
| 93 Laserbeast | 2224 Magic Reindeer Bell, 4508 Unearthly Synthoid, 4510 Radioactive Synthoid, 4512 Mysterious Synthoid, 4514 Haunted Synthoid |
| 94 Cool | 2266 Crystal Glaive |
| 95 Charging Geiger Counter | 2286 Dead Geiger Counter |
| 96 Heavenly | 2386 Heavenly Scythe |
| 97 Hammer Time | 2388 Heartbreaker Hammer |
| 98 Dragonborn With A Silver Spoon | 2450 Diamond Dragon |
| 99 Burning Eyes | 2476 Burning Eyes, 4208 Demonic Horns |
| 100 Lightning Shield | 2420 Super Logo - MightyBOOSH |
| 101 Summoned Genie | 2484 Onisim's Genie |
| 102 Marshmallow Strike | 2512 Marshmallow Basket |
| 103 Egg Hunting | 2558 Egg-Hunting Basket |
| 104 Searching Easter Basket | 2560 Full Egg-Hunting Basket |
| 105 Flame Scythe | 2572 Flame Scythe |
| 106 Legendary Swordmaster | 2592 Legendary Katana |
| 107 In The Spotlight | 2646 Spotlight `[SPOTLIGHT]` |
| 108 Electric Arrows | 2720 Electric Bow |
| 112 Pineapple Magic | 2732 Pineapple Block `[NORMAL]` |
| 113 Double Pineapple Magic | 2746 Sugarloaf Pineapple Block `[NORMAL]` |
| 114 Triple Pineapple Magic | 2748 Roasted Pineapple Block `[LAVA]` |
| 115 Ultimate Pineapple Magic | 2750 Frozen Pineapple Block `[ICE]` |
| 116 Pineapple Power | 2752 Pineapple Launcher |
| 117 Demonic Force | 2754 Demonic Arm |
| 118 Lightning Spear | 2756 The Gungnir |
| 119 Poseidon's Power | 2802 Poseidon's Trident |
| 120 Fiery Pet | 2854 Phoenix Pacifier |
| 121 Wizardly Force | 2866 Wizard's Staff |
| 122 Fighting Dirty | 2876 BLYoshi's Free Dirt |
| 123 Soccer Skills | 2878 FC Cleats, 2880 Man U Cleats |
| 124 Pigskin Pro | 2888 Pigskin |
| 125 Ball n' Glove | 2886 Baseball Glove |
| 126 Ballin' | 2890 Basketball |
| 127 Tennis Ace | 2906 Tennis Racquet |
| 128 Flames of Ajanti | 2910 Emerald Staff |
| 129 Dig, Dug. | 2952 Digger's Spade |
| 130 Slightly Damp | 2970 Ring Of Water |
| 131 Howlin' Mad | 2992 Wolf Whistle `[CONSUMABLE]` |
| 132 Victory Howl | 2994 Great Wolf Totem `[NORMAL]` |
| 133 Fire Hose | 3066 Fire Hose |
| 134 Devouring Souls | 3124 Soul Orb |
| 135 Pet Slime | 3166 Pet Slime, 3168 Strawberry Slime |
| 136 Icy Axe | 3214 Axe Of Winter |
| 137 Cold As Ice | 3238 Magical Carrot |
| 138 T-Shirt Cannon | 3274 T-Shirt Cannon |
| 139 Party Blaster | 3300 Party Blaster |
| 140 Dark Cult | 3416 Dark Cult Hood |
| 141 Snake Mastery | 3418 Serpent Staff |
| 142 Lucky Dragon | 3430 Lucky Pendant |
| 143 A Little Fishy | 3464 Mermaid Tail |
| 144 Sharing Flowers | 3476 Spring Bouquet |
| 145 Carrying a Torch | 3578 Hand Torch |
| 146 Candy Blast | 3596 Pinata Pal |
| 147 Pickin' N' Climbin' | 3588 Climbing Picks |
| 148 Brainpower | 3678 Thinking Cap |
| 149 Flame On! | 3680 Phlogiston |
| 150 Too Many Locks! | 3686 Toy Lock-Bot |
| 151 Hunting Ghosts | 3716 Neutron Gun |
| 152 Slimed! | 3728 Ectoplasm Sample `[CONSUMABLE]` |
| 153 Demon Control | 3736 Demon Control Cap |
| 154 Spray Tan | 3742 Spray Tan `[CONSUMABLE]` |
| 155 Precision Tool | 3932 Rock Hammer, 3934 Rock Chisel |
| 156 Slashing Claws | 4110 Flowersaurus Rex, 4252 Mini-Peng |
| 157 Throwing Spear | 4126 Stone Spear |
| 158 Flaming Arrows | 4136 Heatbow |
| 159 Deadly | 4166 Death's Scythe |
| 160 Wheelin' n' Dealin' | 4170 Logarithmic Wheel |
| 161 Bringing Joy | 4260 Present Goblin Disguise |
| 162 Yo! | 4278 Yo-Yo |
| 163 Mmm, Baguette! | 4290 Solsascarf |
| 164 Shocking Pet | 4294 Betty Bluetooth Doll |
| 165 Brain Enhanced | 4324 Biotronic Brain Enhancer `[CONSUMABLE]` |
| 166 Shelly | 4340 Water Spirit Necklace |
| 167 Gem Bonus | 4348 Gemmin' Juice `[CONSUMABLE]` |
| 168 Dishonorable | 4222 Prize Ladder `[NORMAL]` |
| 169 Challenge of Fenrir | 4364 Challenge of Fenrir `[CONSUMABLE]` |
| 170 Rainin' Skulls | 4474 Skull Launcher |
| 171 g-Virus Immunity | 4450 Zombie Brain `[COMPONENT]` |
| 172 Pumpkin Smashing | 4464 AK-8087 |
| 173 Knife Crazy | 4506 Butcher Knife |
| 174 Dragoscarf | 4590 Zraei's Dragoscarf |
| 175 Food: Fishing Gems | 4592 Homemade Fish Taco `[CONSUMABLE]` |
| 176 Food: Tree Growth | 4594 Apple Strudel `[CONSUMABLE]` |
| 177 Food: Surgery XP | 4596 Berry Crepes `[CONSUMABLE]` |
| 178 Food: Superhero Gems | 4598 BBQ Bacon Burger `[CONSUMABLE]` |
| 180 Food: Breaking Gems | 4604 Arroz Con Pollo `[CONSUMABLE]` |
| 181 Food: Fishing Skill | 4600 Beer-Battered Fish And Chips `[CONSUMABLE]` |
| 182 Irradiated | 4656 Uranium Necklace |
| 183 Confetti | 4660 Confetti Cannon |
| 184 Food: Pet Gems | 4674 Chips And Guacamole `[CONSUMABLE]` |
| 185 Energized Horn | 4746 Diamond Horn, 4748 Diamond Horns, 4750 Diamond Devil Horns |
| 186 Super Pineapple Magic | 4784 Statue Block `[NORMAL]` |
| 187 Double Super Pineapple Magic | 4786 Statue Eye `[NORMAL]` |
| 188 Triple Super Pineapple Magic | 4788 Statue Headdress `[NORMAL]` |
| 189 Ultimate Super Pineapple Magic | 4790 Statue Nose `[NORMAL]` |
| 190 Food: Consumable XP | 4768 Pineapple Turnover `[CONSUMABLE]` |
| 191 Whipped Up | 4778 Adventurer's Whip |
| 192 Blushing Red | 4766 Cherry `[CONSUMABLE]` |
| 193 Lightning Trails | 4988 Speed Medallion |
| 194 Burning Hands | 4996 Burning Hands |
| 195 Dripping Wet! | 4844 Small War Balloon `[CONSUMABLE]`, 4846 Medium War Balloon `[CONSUMABLE]`, 4848 Large War Balloon `[CONSUMABLE]` |
| 197 Balloon-Proof | 4842 Balloon Repellent `[CONSUMABLE]` |
| 200 I'm On A Shark! | 4960 Megalodon, 5208 Demon Megalodon |
| 201 Diggin' It | 4956 Emerald Pickaxe |
| 202 Balloon Slinger! | 4840 Balloon Launcher |
| 203 Calm nerves. | 5114 Tea `[CONSUMABLE]` |
| 205 Neon Gum! | 5262 Neon Gum `[CONSUMABLE]` |

## 2. Punch damage, ranges, item effects

### 2.1 Punch damage (C)

- `GameClient::GetPunchDamage @ 00518640` = `max(0, int(6 + damageAdd))`. `damageAdd` is the sum of field 0x2c
  over active playmods plus the item-effect `punch_damage_mod` total.
- Tile hit points are `HP column × 6` (`ItemInfoManager::Load @ 0077b450`, byte `ItemInfo+0x40`), so the HP
  column of `item_definitions.txt` is "bare-fist hits". This confirms the `fist_damage = 6` constant our server
  already uses with the items.dat durability byte.
- `Tile::ApplyDamage @ 0078dfc0` adds the damage to the tile's damage value (`Tile+0x30`, capped at max HP) and
  sets the heal deadline `Tile+0x34 = now + healSeconds × 1000`. Item 718 always takes 1 damage.
  `Tile::GetHealthPercent @ 0078e1f0` = `1 − damage / HP`.
- `GameWorld::HandleTileChangeRequest @ 005afa70` (call site 005b20c2) applies
  `int(GetPunchDamage() × Battle::BlockDamageModifier() + 0.5)` and answers with update type 8 carrying the
  applied damage. `Battle::BlockDamageModifier @ 005d27a0` belongs to game-generator battles; its value outside
  a battle was not traced (U, expected 1.0).

Hits to break = `ceil(HP×6 / (6 + add))`. Example: HP 3 (18 points) is 3 hits with fist or pickaxe (8),
HP 4 (24) is 4 with fist and 3 with a pickaxe, HP 10 (60) is 10 against 8.

### 2.2 Punch and build range (C)

- State packet bytes 2 and 3 carry `0x80 + add` (1.3). Server-side limits: `GetMaxBuildRangeTiles @ 00516e30`
  and `GetMaxPunchRangeTiles @ 00516e40` both return `add + 2` tiles; the summed add is capped at 2.
- The reach test in `HandleTileChangeRequest` works in pixels: `range × 32` around the player box, with the
  20 px / 30 px player size as margin (I for the exact rectangle).
- No playmod row sets build range (field 0x38). It comes only from `build_range_mod` item effects.
- Related `config.txt` limits: `max_punch_pixels_before_ban|260`, `max_distance_to_use_tile|10`,
  `punch_dist_tiles_to_punish|8`, `max_punches_per_minute|300`, `punches_per_minute_to_ban|400`.

Damage and range modifiers by playmod (generated from the PlayModDB rows; full item lists in 1.5):
| add | playmods | granting items |
|---|---|---|
| damage +12 | 70 Flamethrowin' | 1748 Flamethrower |
| damage +2 | 7 Enhanced Digging, 42 Dragonborn, 44 Death To Blocks!, 57 Dragonborn, 61 Black Lightning, 62 Rainbows!, 64 Dragonborn, 71 Legendary!, 72 Legendary!, 75 Ring of Force, 79 Chaos, 83 Dragondead, 90 Dragonborn, 91 Mystical Ice, 97 Hammer Time, 98 Dragonborn With A Silver Spoon, 105 Flame Scythe, 106 Legendary Swordmaster, 117 Demonic Force, 120 Fiery Pet, 128 Flames of Ajanti, 135 Pet Slime, 136 Icy Axe, 141 Snake Mastery, 147 Pickin' N' Climbin', 150 Too Many Locks!, 159 Deadly, 160 Wheelin' n' Dealin', 194 Burning Hands, 201 Diggin' It | 98 Pickaxe, 734 Cybernetic Arm, 1438 Golden Pickaxe, 1708 Explorer's Shovel, 1836 Diamond Flashaxe, 900 Dragon Hand, 930 Death Ray, 1378 Ice Dragon Hand, 1484 Atomic Shadow Scythe, 1512 Pet Leprechaun, 1648 Unicorn Garland, 1576 Fiesta Dragon, 1780 Legendbot-009, 1782 Dragon of Legend, ... (36 items, see 1.5) |
| damage -1 | 16 Eye Beam, 17 Cupid's Firepower, 34 Infected, 63 Fishy, 68 Squirt Gun, 134 Devouring Souls, 144 Sharing Flowers | 138 Cyclopean Visor, 2976 Cybernetic Eye, 366 Heartbow, 1464 Golden Heartbow, 764 g-Virus, 1542 Battle Trout, 1676 Squirt Gun, 3124 Soul Orb, 3476 Spring Bouquet |
| damage -4 | 129 Dig, Dug., 155 Precision Tool | 2952 Digger's Spade, 3932 Rock Hammer, 3934 Rock Chisel |
| damage -5 | 27 Black Magic | 590 Cursed Wizard Hat |
| damage -6 | 47 Dr. Destructo! | 1010 Destructo Ray |
| punch range +6 | 47 Dr. Destructo! | 1010 Destructo Ray |
| punch range +2 | 151 Hunting Ghosts | 3716 Neutron Gun |
| punch range +1 | 16 Eye Beam, 17 Cupid's Firepower, 63 Fishy, 68 Squirt Gun, 70 Flamethrowin', 71 Legendary!, 72 Legendary!, 94 Cool, 96 Heavenly, 98 Dragonborn With A Silver Spoon, 99 Burning Eyes, 106 Legendary Swordmaster, 108 Electric Arrows, 117 Demonic Force, 119 Poseidon's Power, 120 Fiery Pet, 133 Fire Hose, 134 Devouring Souls, 138 T-Shirt Cannon, 144 Sharing Flowers, 148 Brainpower, 149 Flame On!, 157 Throwing Spear, 158 Flaming Arrows, 162 Yo!, 170 Rainin' Skulls, 172 Pumpkin Smashing, 191 Whipped Up, 202 Balloon Slinger! | 138 Cyclopean Visor, 2976 Cybernetic Eye, 366 Heartbow, 1464 Golden Heartbow, 1542 Battle Trout, 1676 Squirt Gun, 1748 Flamethrower, 1780 Legendbot-009, 1782 Dragon of Legend, 2266 Crystal Glaive, 2386 Heavenly Scythe, 2450 Diamond Dragon, 2476 Burning Eyes, 4208 Demonic Horns, ... (32 items, see 1.5) |
| punch range -1 | 27 Black Magic, 34 Infected, 155 Precision Tool | 590 Cursed Wizard Hat, 764 g-Virus, 3932 Rock Hammer, 3934 Rock Chisel |

### 2.3 Item effects, the newer data-driven system (C for parsing and data, I for semantics)

Newer items declare their effect in `item_definitions.txt` instead of the hard-coded playmod table:

`item_effect|<EFFECT_KEY>|<display name>|<on message>|<off message>|<key>|<value>|...|`, optionally followed by
`effect_flag|<n>|`. Keys accepted by `ItemInfoManager::Load @ 0077b450`: `color`, `punch_type_mod`,
`punch_damage_mod`, `punch_range_mod`, `punch_power_mod`, `build_range_mod`, `gravity_mod`, `speed_mod`,
`speed_mod_water`, `accel_mod`, `fire_damage_mult`, `show_info_when_entering_world`, `priority`, and the
chance pairs `grow_rate_mod`, `xp_mod`, `gem_mod`, `seed_mod`, `block_mod` each with `<key>_chance`.

Per player, `ItemEffectManager` holds the active keys: `AddEffect @ 004c4320` on wear,
`OnRemoveClothes @ 004c6660` / `RemoveEffect @ 004c4a60` on unwear, console lines
`` <text> (`$<name>`` mod added) `` / `` (`$<name>`` mod removed) `` with `audio/dialog_confirm.wav` on removal,
`GetActiveEffects @ 004c4e80` and `GetModTotal @ 004c64c0` sum them into the same state packet as playmods.
Chance mods are rolled per action in `GetModWithChance @ 004c6110` against `RandomRangeFloat(0, 100)`; the
seed and block bonuses skip items with rarity 999 or the SEEDLESS / DROPLESS flag.

| item | key | effect |
|---|---|---|
| 5020 Prismatic Aura | DIAMOND_AURA | `effect_flag\|1\|` (U which state flag; the PlayMod double-jump bit is 0x2 = bit 1) |
| 5322 Zephyr Helm | ZEPHYR_HELM | `effect_flag\|1\|` |
| 5088 Ghastly Robe | GHOSTLY_ROBE | punch_type_mod 58 |
| 5206 Cloak of Falling Waters | WATERFALL_CAPE | punch_type_mod 79, punch_range_mod 1, punch_power_mod 300 |
| 5264 Neon Nerves | NEON_NERVES | speed_mod 60 |
| 5276 Celestial Lance | CELESTIAL_LANCE | punch_type_mod 47 |
| 5424 Winter Frost Bow | WINTER_FROST_BOW | punch_type_mod 4, punch_range_mod 1 |
| 5078, 5126, 5128, 5130, 5132 Ancestral Totem of Wisdom L1-5 | BONUS_XP.. | xp_mod 100, chance 5, 6, 7, 8, 9 % |
| 5080, 5144..5150 Ancestral Tesseract of Dimensions L1-5 | BONUS_BLOCK.. | block_mod 1, chance 5..9 % |
| 5082, 5162..5168 Ancestral Seed of Life L1-5 | BONUS_GROWTIME.. | grow_rate_mod 1..5, chance 100 |
| 5084, 5180..5186 Ancestral Lens of Riches L1-5 | BONUS_GEMS.. | gem_mod 100, chance 5..9 % |

## 3. Consumables

### 3.1 Dispatch

- (C) Table `gConsumables`: 248 `ConsumableDef` rows built by the static initializer at 00475430 with
  `ConsumableDef(itemID, eConsumableType, a, b, s1, s2, s3, c, d) @ 005cd490`, closed by a type-14 row.
  `GameWorld::ConsumableType(item) @ 005bf8c0` finds the row for an item.
- (C) `GameWorld::OnUseConsumableItem @ 005bf910` is the dispatcher. Ghidra failed to decompile it, so the
  rules here come from its string and call sequence. Refusals: `Can't use consumables here!`
  (`World::ConsumablesAreJammed @ 0073d5d0`), `You can't use that here.`, `Click on a person to use this.`,
  `Use that on somebody else!`, `The Xenonite Crystal won't let me use <item>!`,
  `` `4Don't waste your <item>! You are already using one.`` `` and the per-row message.
- (C) Success path `GameWorld::ConsumableConsume @ 005bf600`: XP equal to the count used (×3 with playmod 190),
  `AchievementEvent(6)`, item removed from the inventory.
- (I) Type meanings, from the rows: 0 = individually coded item, 1 = combine `b` of them into item `c`,
  2 = apply the item's playmod (1.5) for the table duration (1.4), 3 = food (`` `:D`#YUM!`` ``),
  4 = grow spray (`d` = hours added: 228 → 1, 1778 → 24, 1062 → 720), 5 = world blast, 6 = event spawner
  (`c` = event: 722 → 9, 2306 → 25, 2382 → 28), 7 = fishing bait, 8 = forge fragment (×100), 9 = sewing bolt,
  10 = cooking, 11 = paint bucket, 12 = hair dye (`d` = colour), 13 = chemsynth tool, 14 = terminator.
- (I) Column `a` is a target bit set: 1 = use on a player, 3 = self only (row message such as
  `No sharing apples!`), 4 = use on a tile, 8 = stack combine, 32 = dialog item. Bit meanings were not traced.
- Other strings (C): grow spray `Tap on a growing tree to use this.`,
  `This tree has already bloomed, don't waste your spray on it!`, result `` aged `$N`` hours `` / `days` /
  ` grew to full size!`; coin `flipped a coin... HEADS!` / `TAILS!`; antidote ` cured `;
  `Requires 200 Fireworks to launch!`.

### 3.2 Timed playmod consumables (type 2) (C)

Effect columns are the PlayModDB values: speed/gravity/knockback deltas, flag bits (historical server), fx id.
| item | playmod | duration s | effect | target bits (a) | refusal message |
|---|---|---|---|---|---|
| 126 Devil Horns | 8 Devil Horns | 1800 | flags 0x40 | 1 |  |
| 128 Golden Halo | 9 Angelic Halo | 1800 | flags 0x80 | 1 |  |
| 196 Blueberry | 2 Feelin' Blue | 3600 |  | 1 |  |
| 4766 Cherry | 192 Blushing Red | 1800 |  | 1 |  |
| 274 Freeze Wand | 11 Frozen | 20 | flags 0x800 | 1 |  |
| 276 Fire Wand | 12 Fireball | 1 |  | 1 |  |
| 278 Curse Wand | 13 Curse | 600 | flags 0x1000 | 1 |  |
| 732 Ban Wand | 31 Ban | 30 | flags 0x2000 | 1 |  |
| 408 Duct Tape | 21 Duct Tape | 600 | flags 0x2000 | 1 |  |
| 338 Das Red Balloon | 15 Floating! | 2 | gravity -1030 | 1 |  |
| 368 Mud Glob | 18 Muddy | 3 | speed -60, gravity +300 | 1 |  |
| 528 Lucky Clover | 25 Lucky! | 1800 | flags 0x8000 | 1 |  |
| 540 Green Beer | 26 Envious | 900 |  | 1 |  |
| 614 Rotten Egg | 20 Stinky | 300 | flags 0x4000 | 1 |  |
| 676 Apple | 29 Doctor Repulsion | 86400 |  | 3 | No sharing apples! |
| 712 Habanero Pepper | 32 ON FIRE!!! | 5 | speed +120, flags 0x20000 | 1 |  |
| 4258 Wasabi Peas | 32 ON FIRE!!! | 5 | speed +120, flags 0x20000 | 65 |  |
| 960 Habanero Cheese Bread | 32 ON FIRE!!! | 5 | speed +120, flags 0x20000 | 1 |  |
| 750 Rabbit's Foot | 25 Lucky! | 1800 | flags 0x8000 | 1 |  |
| 764 g-Virus | 34 Infected | 35 | speed -75, gravity +600, dmg -1, punchRange -1, flags 0x10000 | 1 |  |
| 868 Milk | 39 Strong Bones | 7200 |  | 1 |  |
| 1368 Snowball | 56 Frozen | 2 | flags 0x800 | 1 |  |
| 1056 Songpyeon | 25 Lucky! | 1800 | flags 0x8000 | 1 |  |
| 1602 Mint Julep | 65 Minty | 900 |  | 1 |  |
| 1634 Coffee | 66 Caffeinated | 5 | speed +120, flags 0x4000 | 1 |  |
| 1772 Bubble Gum | 15 Floating! | 2 | gravity -1030 | 1 |  |
| 1964 Devilfruit | 8 Devil Horns | 1800 | flags 0x40 | 1 |  |
| 1988 Doppelganger Potion | 82 Haunted | 300 | flags 0x40000 | 1 |  |
| 2002 Golden Apple | 29 Doctor Repulsion | 86400 |  | 1 |  |
| 384 Valentine | 19 Valentine | 3600 |  | 17 |  |
| 1662 Spike Juice | 67 Spikeproof | 5 | flags 0x8600 | 3 | You can only use `5Spike Juice`` on yourself! |
| 388 Perfume | 20 Stinky | 300 | flags 0x4000 | 1 |  |
| 3742 Spray Tan | 154 Spray Tan | 60 |  | 1 |  |
| 4324 Biotronic Brain Enhancer | 165 Brain Enhanced | 1800 |  | 3 | Enhance your own brain! |
| 4348 Gemmin' Juice | 167 Gem Bonus | 1800 |  | 3 | Don't set the juice loose! |
| 4602 Onion | 20 Stinky | 300 | flags 0x4000 | 1 |  |
| 5114 Tea | 203 Calm nerves. | 60 |  | 1 |  |
| 4842 Balloon Repellent | 197 Balloon-Proof | 600 | flags 0x4000000 | 3 |  |
| 5262 Neon Gum | 205 Neon Gum! | 5 | speed +60 | 3 | `5Neon Gum`` is so rare and special you couldn't possibly share it! |
| 1474 Eggs Benedict | 60 Food: Extra XP | 1800 | flags 0x8000 | 3 |  |
| 4768 Pineapple Turnover | 190 Food: Consumable XP | 1800 | flags 0x8000 | 3 |  |
| 4592 Homemade Fish Taco | 175 Food: Fishing Gems | 1800 | flags 0x8000 | 3 |  |
| 4594 Apple Strudel | 176 Food: Tree Growth | 1800 | flags 0x8000 | 3 |  |
| 4596 Berry Crepes | 177 Food: Surgery XP | 1800 | flags 0x8000 | 3 |  |
| 4598 BBQ Bacon Burger | 178 Food: Superhero Gems | 1800 | flags 0x8000 | 3 |  |
| 4600 Beer-Battered Fish And Chips | 181 Food: Fishing Skill | 1800 | flags 0x8000 | 3 |  |
| 4604 Arroz Con Pollo | 180 Food: Breaking Gems | 1800 | flags 0x8000 | 3 |  |
| 4674 Chips And Guacamole | 184 Food: Pet Gems | 1800 | flags 0x8000 | 3 |  |

### 3.3 Full consumable table (C)


**eConsumableType 0** (70 defs)

1280 Birth Certificate (a=32); 2580 Change of Address (a=32); 1360 Winter Gift (a=32); 386 Candy Heart (a=1); 616 Cuddly Bunny (a=1); 618 Psychotic Bunny (a=1); 2380 Henchman (a=4); 2556 Cursed Jet Engine (a=4); 2730 Pineapple Air Freshener (a=4); 3868 Harvest Horn (a=4); 4736 Luchador Announcer (a=4); 752 Flipping Coin (a=0); 782 Antidote (a=1); 822 Water Bucket (a=36); 834 Fireworks (a=0); 1406 Skyrocket (a=0); 4754 Super Exploding Pineapple (a=0); 1680 Super Fireworks (a=0); 874 Egg (a=4); 962 Tomato (a=4); 1050 Secret Of Growtopia (a=0); 1066 Sky Lantern (a=4); 1220 Sigil Of K'Tesh (a=0); 1404 Door Mover (a=4); 1488 Experience Potion (a=0); 1826 Autumn Bomb (a=0); 2236 Holiday Cheer Bomb (a=0); 1866 Block Glue (a=4); 2480 Megaphone (a=0); 2734 Pineapple (a=1); 4752 Super Pineapple (a=1); 2966 Enchanted Spatula (a=4); 3062 Pocket Lighter (a=4); 3064 Water Balloon (a=4); 2992 Wolf Whistle (a=0); 3102 Eldritch Flame (a=4); 3196 Nuclear Fuel (a=4); 3204 Tree Decorations (a=4); 3240 Hot Chocolate (a=1); 3400 Love Potion #8 (a=4); 3410 Silkworm Toy (a=36); 3560 Lock Mover (a=4); 3628 Silkworm Leash (a=36); 3630 Silkworm Saddle (a=36); 3676 Pet Trainer Whistle (a=4); 3684 Lock-Bot Remote (a=4); 3704 Paper Airplane (a=4); 4284 Rubber Band Airplane (a=4); 3720 Ghost Jar (a=4); 3722 Ghost-In-A-Jar (a=4); 3728 Ectoplasm Sample (a=4); 3740 Root Beer (a=1); 3896 Silkworm Soul (a=4); 3936 Fossil (a=4); 4134 Polished Fossil (a=4); 4132 Fossil Brush (a=4); 4230 Ramune (a=65); 4232 Pow Stones (a=67, msg "Too tasty to share!"); 4256 Popcorn (a=67, msg "Too tasty to share!"); 4366 Party Screamer (a=0); 4364 Challenge of Fenrir (a=0); 4370 Party Popper (a=0); 4378 Party Cake (a=1); 4574 Disgusting Mess (a=1); 4672 Avocado (a=4); 4666 Lemon (a=1); 4756 Can Of Beans (a=65); 4844 Small War Balloon (a=4); 4846 Medium War Balloon (a=4); 4848 Large War Balloon (a=4)

**eConsumableType 1** (29 defs)

| item | need | result | flags a | fail msg | success msg |
|---|---|---|---|---|---|
| 2000 Dragon Bone | 20 | 1998 Skeletal Dragon Claw | 8 | `6There aren't enough bones here to make anything. Get more!`` | `5ZAP! When stuck together, the bones come to life!`` |
| 1212 Lock of Black Fur | 25 | 1190 Black Cat Leash | 8 | `6There's just not enough fur here to make anything. Get more!`` | `5SQUISH! The fur forms into a cuddly black cat!`` |
| 1510 Blarney Pebble | 10 | 1512 Pet Leprechaun | 8 | `6The legend says you need 10 Blarney Pebbles!`` | `5ZING! A Leprechaun appears!`` |
| 1234 Devil Wing Fragment | 4 | 1206 Devil Wings | 8 | `6There aren't enough wings here to make anything. Get more!`` | `5SQUISH! You built a pair of Devil Wings!`` |
| 1976 Teeny Tiny Skull | 10 | 1974 Nightmare Magnifying Glass | 8 | `6There aren't enough skulls here to make anything. Get more!`` | `5SQUISH! You can only see what you made with the help of a Nightmare Magnifying Glass!`` |
| 1152 Zorbnik DNA | 10 | 1150 Zorbnik Leash | 8 | `6There's just not enough DNA here to make anything.  Get more!`` | `5BLOINK!  A pet Zorbnik is born!`` |
| 2288 Party Confetti | 100 | 2284 Weather Machine - Party | 0 | `6There's just not enough here to start a party. Get more!`` | `5The confetti merges before your eyes into a `2Weather Machine - Party``!`` |
| 2290 Party Tunes | 100 | 2282 Party Boombox | 0 | `6There's just not enough here to start a party. Get more!`` | `5Arranging the notes in just the right order, you've created a `2Party Boombox``!`` |
| 2034 Comet Dust | 200 | 2035 Starseed | 0 | `6The dust is still whirling. It needs more matter to coalesce!`` | `5The Comet Dust compresses down into a shining Starseed!`` |
| 2036 Antimatter Dust | 200 | 2037 Galactic Starseed | 0 | `6The dust is still whirling. It needs more matter to coalesce!`` | `5The Antimatter Dust compresses down into a shining Galactic Starseed!`` |
| 2410 Emerald Shard | 200 | 2408 Emerald Lock | 0 | `6The shards wiggle violently, but can't quite combine.`` | The `2Emerald Shards`` fuse into a shiny new `2Emerald Lock``!`` |
| 4426 Ruby Shard | 200 | 4428 Ruby Lock | 0 | `6The shards wiggle violently, but can't quite combine.`` | The `4Ruby Shards`` fuse into a shiny new `4Ruby Lock``!`` |
| 2412 Cloverleaf | 4 | 528 Lucky Clover | 0 | `6It takes four leaves for a clover to be lucky.`` | `2You made a Lucky Clover!`` |
| 2400 Lucky Horseshoe | 4 | 2402 Irish Sport Horsie | 8 | `6Your horse would be crippled with less than 4 horseshoes!`` | `2You've tamed an Irish Sport Horse!`` |
| 3110 Cape Tatters | 25 | 1166 Vampire Cape | 8 | `6You need 25 tatters to make a cape!`` | `2You crafted a Vampire Cape!`` |
| 3122 Teeny Wing Fragment | 16 | 3120 Teeny Devil Wings | 8 | `6There aren't enough fragments here to make anything. Get more!`` | `5SQUISH! You built a pair of Teeny Devil Wings!`` |
| 4490 Mutated Cell | 200 | 4455 Mutated Seed | 0 | `6Cells are very small. You'll need more!`` | `5The Mutated Cells have formed a Mutated Seed!`` |
| 3318 Silk Thread - Red | 100 | 3336 Silk Bolt - Red | 0 | `6There aren't enough threads here to make a bolt. Get more!`` | `5Silky!`` |
| 3320 Silk Thread - Green | 100 | 3338 Silk Bolt - Green | 0 | `6There aren't enough threads here to make a bolt. Get more!`` | `5Silky!`` |
| 3322 Silk Thread - Blue | 100 | 3340 Silk Bolt - Blue | 0 | `6There aren't enough threads here to make a bolt. Get more!`` | `5Silky!`` |
| 3324 Silk Thread - Black | 100 | 3342 Silk Bolt - Black | 0 | `6There aren't enough threads here to make a bolt. Get more!`` | `5Silky!`` |
| 3326 Silk Thread - White | 100 | 3344 Silk Bolt - White | 0 | `6There aren't enough threads here to make a bolt. Get more!`` | `5Silky!`` |
| 3328 Silk Thread - Grey | 100 | 3346 Silk Bolt - Grey | 0 | `6There aren't enough threads here to make a bolt. Get more!`` | `5Silky!`` |
| 3330 Silk Thread - Yellow | 100 | 3348 Silk Bolt - Yellow | 0 | `6There aren't enough threads here to make a bolt. Get more!`` | `5Silky!`` |
| 3332 Silk Thread - Purple | 100 | 3350 Silk Bolt - Purple | 0 | `6There aren't enough threads here to make a bolt. Get more!`` | `5Silky!`` |
| 3334 Silk Thread - Aqua | 100 | 3352 Silk Bolt - Aqua | 0 | `6There aren't enough threads here to make a bolt. Get more!`` | `5Silky!`` |
| 3890 Wool | 100 | 3892 Wool Bolt | 0 | `6There isn't enough wool here to make a bolt. Get more!`` | `5Wooly!`` |
| 4236 Extractium Shard | 10 | 4234 Extractium Ore | 0 | `6You need more shards!`` | `5The shards fuse!`` |
| 5256 Pumpkin Candy | 100 | 5234 Demented Cowl | 0 | `6You'll need more pumpkins than that!`` | `5The candy combines! |

**eConsumableType 2** (48 defs)

126 Devil Horns (a=1); 128 Golden Halo (a=1); 196 Blueberry (a=1); 4766 Cherry (a=1); 274 Freeze Wand (a=1); 276 Fire Wand (a=1); 278 Curse Wand (a=1); 732 Ban Wand (a=1); 408 Duct Tape (a=1); 338 Das Red Balloon (a=1); 368 Mud Glob (a=1); 528 Lucky Clover (a=1); 540 Green Beer (a=1); 614 Rotten Egg (a=1); 676 Apple (a=3, msg "No sharing apples!"); 712 Habanero Pepper (a=1); 4258 Wasabi Peas (a=65); 960 Habanero Cheese Bread (a=1); 750 Rabbit's Foot (a=1); 764 g-Virus (a=1); 868 Milk (a=1); 1368 Snowball (a=1); 1056 Songpyeon (a=1); 1602 Mint Julep (a=1); 1634 Coffee (a=1); 1772 Bubble Gum (a=1); 1964 Devilfruit (a=1); 1988 Doppelganger Potion (a=1); 2002 Golden Apple (a=1); 384 Valentine (a=17); 1662 Spike Juice (a=3, msg "You can only use `5Spike Juice`` on yourself!"); 388 Perfume (a=1); 3742 Spray Tan (a=1); 4324 Biotronic Brain Enhancer (a=3, msg "Enhance your own brain!"); 4348 Gemmin' Juice (a=3, msg "Don't set the juice loose!"); 4602 Onion (a=1); 5114 Tea (a=1); 4842 Balloon Repellent (a=3); 5262 Neon Gum (a=3, msg "`5Neon Gum`` is so rare and special you couldn't possibly share it!"); 1474 Eggs Benedict (a=3); 4768 Pineapple Turnover (a=3); 4592 Homemade Fish Taco (a=3); 4594 Apple Strudel (a=3); 4596 Berry Crepes (a=3); 4598 BBQ Bacon Burger (a=3); 4600 Beer-Battered Fish And Chips (a=3); 4604 Arroz Con Pollo (a=3); 4674 Chips And Guacamole (a=3)

**eConsumableType 3** (32 defs)

406 Blueberry Pie (a=1); 950 Bread (a=1); 958 Blueberry Muffin (a=1); 964 Pizza (a=1); 966 Apple Pie (a=1); 968 Cheeseburger (a=1); 1058 Harmony Mooncake (a=1); 1094 Peace Mooncake (a=1); 1098 Prosperity Mooncake (a=1); 1096 Longevity Mooncake (a=1); 3870 Ancestor Mooncake (a=1); 1828 Balance Mooncake (a=1); 1208 Candy Corn (a=1); 1374 Tangyuan (a=1); 1580 Burrito (a=1); 3228 Snowcone (a=1); 3404 Sour Lollipop (a=1); 3406 Sweet Lollipop (a=1); 3428 Potato (a=1); 3474 Maki Roll (a=1); 3536 Homeopathic Medicine (a=1); 3546 Fish And Chips (a=1); 3600 Fish Taco (a=1); 3622 Pineapple Daiquiri (a=1); 3816 Tamago Sushi (a=1); 3836 Honey (a=1); 4410 Gruel (a=1); 4422 Chocolate Heart (a=1); 4668 Corn (a=1); 4764 Pineapple Slice (a=1); 4982 Orange (a=1); 4984 Orange Juice (a=1)

**eConsumableType 4** (3 defs)

228 Grow Spray Fertilizer (a=4, d=1); 1062 Ultra Grow Spray (a=4, d=720); 1778 Deluxe Grow Spray (a=4, d=24)

**eConsumableType 5** (8 defs)

830 Beach Blast (a=32, c=834, d=100); 942 Desert Blast (a=32); 1136 Mars Blast (a=32); 1060 Harvest Moon Blast (a=32); 1402 Thermonuclear Blast (a=32); 1532 Undersea Blast (a=32); 3562 Cave Blast (a=32); 4774 Jungle Blast (a=32)

**eConsumableType 6** (3 defs)

722 Pinata Whistle (a=0, c=9, d=1); 2306 Party-In-A-Box (a=0, c=25, d=1); 2382 Crime Wave (a=0, c=28, d=1)

**eConsumableType 7** (11 defs)

2914 Wiggly Worm (a=36); 3012 Shiny Flashy Thing (a=36); 3016 Fishing Fly (a=36); 3014 Salmon Eggs (a=36); 3020 Whizmo Gizmo (a=36); 3018 Shrimp Lure (a=36); 3098 Otherworldly Bait (a=36); 4246 Minor Otherworldly Bait (a=36); 4248 Lesser Otherworldly Bait (a=36); 3218 Candy Cane Bait (a=36); 3432 Catch-of-the-Day Bait (a=36)

**eConsumableType 8** (13 defs)

| item | need | result | flags a | fail msg | success msg |
|---|---|---|---|---|---|
| 3184 Shield Fragment | 100 | 3192 Warrior's Shield | 0 | `4You'll need more fragments to make a shield!`` |  |
| 3186 Tempered Steel Fragment | 100 | 3190 Sword Blade | 0 | `4You'll need more fragments to make a blade!`` |  |
| 3242 Tempered Axe Fragment | 100 | 3244 Icy Axe Blade | 0 | `4You'll need more fragments to make a blade!`` |  |
| 3302 Tempered Party Tunes | 100 | 3304 80's Tape Deck | 0 | `4You'll need more tunes to make something!`` |  |
| 3310 Steampunk Sprocket | 100 | 3312 Steampunk Gearbox | 0 | `4You'll need more sprockets to make a gearbox!`` |  |
| 3540 Charbroiled Wolf Emblem | 100 | 3534 Weather Machine - Howling Sky | 0 | `4You'll need more wolves to howl at the moon!`` |  |
| 3612 Deep Iron Ingot | 100 | 3614 Pick Blade | 0 | `4You'll need more deep iron to make a blade!`` |  |
| 3762 Shark Tooth | 100 | 3744 Shark-Tooth Necklace | 0 | `4You'll need more teeth to make a necklace!`` |  |
| 4172 Demonic Skull | 100 | 4174 Death Metal Block | 0 | `4It ain't a party with less than 100 skulls!`` |  |
| 4178 Tempered Steel Spike | 100 | 4180 Spiked Collar | 0 | `4You'll need more spikes than that!`` |  |
| 4334 Spare Body Part | 100 | 4336 Spare Body | 0 | `4You'll need more parts than that!`` |  |
| 4542 Star Iron Ingot | 100 | 4544 Cosmic Bridle | 0 | `4You'll need more iron than that!`` |  |
| 5282 Celestial Dust | 100 | 5284 Celestial Blade | 0 | `4You'll need more dust than that!`` |  |

**eConsumableType 9** (11 defs)

3336 Silk Bolt - Red (a=36); 3338 Silk Bolt - Green (a=36); 3340 Silk Bolt - Blue (a=36); 3350 Silk Bolt - Purple (a=36); 3348 Silk Bolt - Yellow (a=36); 3352 Silk Bolt - Aqua (a=36); 3344 Silk Bolt - White (a=36); 3346 Silk Bolt - Grey (a=36); 3342 Silk Bolt - Black (a=36); 3892 Wool Bolt (a=36); 4804 Silk Bolt - Floral (a=36)

**eConsumableType 10** (1 defs)

| item | need | result | flags a | fail msg | success msg |
|---|---|---|---|---|---|
| 3420 Roasted Cobra | 100 | 3422 Cobra Statuette | 0 | `4You'll need more cobras to make a statuette!`` |  |

**eConsumableType 11** (8 defs)

3478 Paint Bucket - Red (a=4); 3480 Paint Bucket - Yellow (a=4); 3482 Paint Bucket - Green (a=4); 3484 Paint Bucket - Aqua (a=4); 3486 Paint Bucket - Blue (a=4); 3488 Paint Bucket - Purple (a=4); 3490 Paint Bucket - Charcoal (a=4); 3492 Paint Bucket - Varnish (a=4)

**eConsumableType 12** (5 defs)

3822 Red Hair Dye (a=3, d=65535, msg "Don't spill your dye!"); 3824 Green Hair Dye (a=3, d=16711935, msg "Don't spill your dye!"); 3826 Blue Hair Dye (a=3, d=4278190335, msg "Don't spill your dye!"); 3828 Black Hair Dye (a=3, d=255, msg "Don't spill your dye!"); 3830 Shampoo (a=3, d=4294967295, msg "Don't spill your shampoo!")

**eConsumableType 13** (5 defs)

4434 Chemsynth Centrifuge (a=36); 4436 Chemsynth Replicator (a=36); 4438 Chemsynth Catalyst (a=36); 4440 Chemsynth Solvent (a=36); 4442 Chemsynth Stirrer (a=36)

**eConsumableType 14** (1 defs)

0 Blank (a=0)

## 4. Data files

### 4.1 `item_definitions.txt` (C, `ItemInfoManager::Load @ 0077b450`)

One directive per line, fields separated by `|`. Lines starting with `//` or `#` are comments. Item ids must
ascend without gaps (`ItemID's must be in order!`). Every `add_item` / `add_clothes` also creates the seed
item `id + 1` (`ItemInfoManager::CreateSeedVersionOfLastItemAdded @ 0077ad40`), so real items have even ids.
Directives after an item apply to that item. Counts in the supplied file: `add_item` 1432, `add_clothes` 1228.

`add_item|id|name|type|material|visual|storage|frameX|frameY|texture|hash|layer|collision|hp|heal|growmult|recycle|element|`

| # | column | meaning |
|---|---|---|
| 1 | id | item id (even) |
| 2 | name | display name |
| 3 | type | `TYPE_*` name → `eItemType` |
| 4 | material | `MATERIAL_WOOD` 0, `MATERIAL_GLASS` 1, `MATERIAL_ROCK` 2, `MATERIAL_METAL` 3 |
| 5 | visual effect | `eTileVisualEffect` name |
| 6 | storage | `eTileStorage` name (atlas layout: single frame, smart edge, ...) |
| 7, 8 | frameX, frameY | atlas cell |
| 9 | texture | rttex file |
| 10 | hash | texture hash, 0 = computed at load |
| 11 | layer | numeric layer |
| 12 | collision | `eCollisionType` name |
| 13 | HP | fist hits to break; stored ×6 (`ItemInfo+0x40`) |
| 14 | heal seconds | seconds before damage resets (`+0x48`) |
| 15 | grow multiplier | ItemInfo+0x68: each fruit unit of the tree gives RandomRange(1, value) items (OnPunchedTreeWithFruit @005a83b0) |
| 16 | recycle | stored at `+0x90` (U) |
| 17 | element | `EARTH`, `FIRE`, ... ; clothes are forced to 4 |

Item types 2, 3, 9, 10, 12, 26, 31, 36, 43, 52, 101 get EDITABLE automatically unless the item is an
adventure item; type 3 also gets flags 0x20c.

`add_clothes|id|name|type|visual|storage|frameX|frameY|texture|hash|bodypart|p11|p12|` : body part names
`HAT`, `SHIRT`, `PANTS`, `FEET`, `FACEITEM`, `HAND`, `BACK`, `HAIR`, `NECK`; `p11` lands in the material slot
(`+0x08`, U), `p12` in the recycle slot (`+0x90`). Clothes are forced SEEDLESS.

| directive | fields | meaning |
|---|---|---|
| `desc` | text | item description |
| `set_flags` | names | 16-bit word `ItemInfo+0x42`: FLIPPABLE 0x1, EDITABLE 0x2, SEEDLESS 0x4, PERMANENT 0x8, DROPLESS 0x10, NOSELF 0x20, NOSHADOW 0x40, WORLDLOCKED 0x80, BETA 0x100, AUTOPICKUP 0x200, MOD 0x400, RANDGROW 0x800 (also on the seed), PUBLIC 0x1000, FOREGROUND 0x2000, HOLIDAY 0x4000, UNTRADEABLE 0x8000; SERVER_ALTMODE = bit 0x1 of the second word `+0x44` |
| `setup_seed` | `seedId\|seed1\|a\|seed2\|b\|seconds_to_bloom\|s\|max_fruit\|n\|bg_color\|r,g,b,a\|fg_color\|r,g,b,a` | splice parents, grow time, fruit cap, seed colours |
| `force_rarity` | n | rarity (999 = excluded from random rolls) |
| `set_extra_string` | `id\|path\|anim_ms\|n` | extra file and animation time |
| `set_max_can_hold` | `n\|0` | stack cap |
| `set_cook` | n | cooking value |
| `set_lock_power` | tiles | area a lock protects |
| `set_minimum_protocol` | n | minimum client protocol for the item |
| `goodie` | `min\|max\|itemId\|chance[\|NO_BREAK\|NO_HARVEST]` | extra drop, at most 2 per item |
| `setup_provider` | `sound\|ms\|min\|max\|itemId\|minutes\|float` | provider output; minutes stored ×60 |
| `pet_name` | `name\|a\|b\|ability` | battle pet data |
| `set_fx_flags` | names | client FX bits: MULTI_ANIM_START..MULTI_ANIM_END 0x1 (x,y frame list), PING_PONG_ANIM 0x2, OVERLAY_OBJECT 0x4, OFFSET_UP 0x8, DUAL_LAYER 0x10, MULTI_ANIM2_START/END 0x20, USE_SKIN_TINT 0x80, SEED_TINT_LAYER1 0x100, SEED_TINT_LAYER2 0x200, RAINBOW_TINT_LAYER1 0x400, RAINBOW_TINT_LAYER2 0x800, GLOW 0x1000 |
| `null_items` / `null_item` | `from\|to` | placeholder ids |
| `item_effect`, `effect_flag` | see 2.3 | data-driven equipment effect |
| `quit_processing_items_now` | | stop reading |

The item → playmod assignment is not in this file; it is the hard-coded table of 1.5.

### 4.2 `config.txt` and `local_config.txt` (C for keys and values; meanings from the file's own comments)

Format `key|value|...`, `#` comments. `local_config.txt`: `add_world_path|dir|firstWorldId` (three paths,
first ids 0, 6132000, 17124000, must ascend), `log_file`, optional `sql_host` override. The database keys
(`sql_host`, `sql_logon`, `sql_password`, database name) hold real credentials and are deliberately not
reproduced.

| group | keys and values |
|---|---|
| ports | `logon_port` 16999; `base_port` 17000 (game UDP = base + id, logon link TCP = base + 1000 + id, admin telnet = base + 2000 + id); `admin_port` 4587 |
| topology | `add_server` ×165, `add_helper` ×10, `downloadServerURL` cdn.growtopiagame.com, `downloadServerPath`, `max_grender_queue` 50 |
| switches | `disable_iap`, `disable_tapjoy`, `enable_beta_message`, `disable_store_item\|<code>` (commented example `zombie_pack`), `emergency_shutdown_message` (blank), `enable_friends` 1, `warp_to_friend_enabled` 1, `consolidate_drops` 1, `world_balance` 1, `auto_import` 1, `allow_world_move_throttling` 1, `use_self_transitioning` 0, `optimize_level` 0, `quick_recycle_mode` 1 |
| versions | `iphone/android/windows/osx_required_version` and `_latest_version` 2.71 (webos 11.18 / 0.00); `version_required_for_beta` 2.57, `access_level_required_for_beta` 2, `hours_played_required_for_beta` 1000, `level_required_for_beta` 50 |
| capacity | `max_clients` 75000, `max_clients_per_world` 65, `high_load_users` 64000, `max_logons_at_once` 5000 (heavy load 250), `max_user_logons_per_cycle` 18 (high load 15), `max_logons_per_server_per_cycle` 20, `max_world_moves_per_server_per_cycle` 120, `max_sent_packets_per_world_per_second` 25000, `max_sent_packets_per_second_to_close_world` 17000, `logon_busy_ratio_tax` 0.11, `player_world_rate_mod` 0.4, `log_high_load_warnings` 0, `enet_loop_timeout` 7000 |
| world | `client_cutoff_to_hide_busy_rooms` 12, `client_cutoff_to_hide_messages` 16, `set_choose_music` audio/mp3/about_theme.mp3, `days_required_to_delete_lock` 179, `delayed_world_delete_time_ms` 120000, `auto_save_seconds` 3600, `world_process_delay_ms` 200, `spawn_min_seconds` 720, `spawn_max_seconds` 1250, `max_npcs` 50, `max_ghosts` 25, `ancient_ghost_spawn_mod` 1, `ancient_ghost_spawn_ratio` 0.20, `min_worlds_for_fossil` 4, `fossil_time` 600, `clean_fossils` 0 |
| economy | `broadcast_cost` 0.60 (gems per person reached, /sb and /cb), `weak_broadcast_cost` 300, `weak_broadcast_range` 1000, `max_people_to_broadcast_to` 0, `broadcast_cooldown_ms` 60000, `friendcast_cooldown_ms` 60000, `sdb_cost` 0, `sdb_clicks` 90, `global_iap_mod` 1, `tapjoy_conversion_rate` 7000, `extra_gem_mul` 0, `extra_gem_mul_chance` 0, `order_process_delay` 900 |
| social, rankings | `max_friends` 400, `max_ignores` 100, `friend_update_interval_ms` 10000, `friend_update_users_per_interval` 6000, `max_rankings_to_track` 1000, `max_wotds_to_track` 2000, `set_ratings_percent_to_save` 1, `set_ratings_world_maint_to_do` 1, `max_admins_to_process_for_alts` 50, `ratings_percent_bonus` 0 |
| events | `holiday` blank (options valentines, apology, stpatricks, easter, cinco, summer, harvest, halloween, christmas, anniversary, appreciation, pineapple; commented `holiday_effect_rate`, `holiday_percent_chance`, `holiday_rare_item_spawn_percent`, `max_growga_npcs`, `super_pineapple_spawn_chance`), `autoholidays` 111111111, `autoholiday_system` 1, `challenge_duration` 7220, `challenge_wait` 82780, `locke_worldtime` 600, `locke_broadcast` 500, `pinata_life` 100, `min_players_for_goblin` 50, `comet_day` 28, `comet_spawntime` 300, `comet_antimatter_odds` 1, `tournament_day_of_month` 7, `tournament_length` 5, `allow_tournament` 1, `virus_seconds` 90, `infections_to_send` 20, `chemsynth_zombie_kills` 40, `zombie_kills_to_win` 4000000, `infections_to_end_world` 2000000, `zombie_seeds_for_apocalypse` 128000, `seconds_to_update_zombie_news` 300, `infections_for_pandemic` 5000000, `zombie_seed_ratio` 0.2, `seconds_to_spawn_zombie_seeds` 600, `faction_war_enable` 1, `faction_war_start_time` 1512454500, `faction_war_prep_phase_duration` 86400, `faction_war_attack_phase_duration` 345600, `faction_war_reward_claim_duration` 604800, `leaderboard_duration` 3600, `leaderboard_calculation_offset` 2 |
| anti-cheat | `setup_hack`, `enable_hack` (16 and 23 disabled; hack 4 for 2.55+), `illegal_android_apps`, `self_reported_dist_to_pickup_to_ban` 80, `max_asap_per_ten_seconds` 120, `asap_per_ten_seconds_to_ban` 5000, `enable_spike_hack_detect_v3` 0, `packets_on_bouncy_at_same_y_to_ban` 28, `max_punch_pixels_before_ban` 260, `lava_walks_to_ban` 1999999, `spike_walks_to_ban` 6, `new_spike_hits_to_ban` 20, `float_hack_check_count` 15 (ban 24), `float_hack_max_speed_x` 290, `float_hack_max_speed_y` 20000000, `ten_float_hack_check_count` 3 (ban 8), `ban_movement_speeds_this_high` 9000, `log_movement_speeds_this_high` 8001, `water_hack_check_to_ban` 14 (warn 4), `punch_dist_tiles_to_warn` 100, `punch_dist_tiles_to_punish` 8 (amount 10), `punch_astar_active` 1, `punch_astar_fail_dist_to_log` 2000, `astar_failed_punish` 2, `max_astar_steps` 300, `ghost_wall_clip_detection_hit_penalty` 2, `on_solid_tile_ten_second_punish` 1.5, `on_solid_tile_minute_punish` 2, `float_ignore_zeroes` 1, `ten_float_ignore_zeroes` 1, `hours_played_required_to_be_veteran` 13.0, `suspicious_ten_vet_mult` 1.5, `suspicious_vet_mult` 2.0, `float_ten_hack_vet_mod` 1.8, `float_hack_vet_mod` 2.8, `suspicious_ten_second_hits_before_ban` 11 (log 5), `suspicious_hits_before_log` 40, `suspicious_hits_before_ban` 45, `max_world_pixels_per_movement` 300 (punish at 700, `max_world_pixels_punish` 1), `double_jumps_to_log` 3, `double_jumps_to_ban` 3, `min_distance_for_los_check` 8, `min_distance_for_los_jump_back` 20, `min_distance_for_los_hack_logging` 30, `min_distance_for_door_entry_hack_logging` 100, `max_movement_before_forced_jump_back` 18, `max_death_packets_before_ban` 12, `max_punches_per_minute` 300, `punches_per_minute_to_ban` 400, `max_distance_to_use_tile` 10, `max_movements_per_minute` 400, `movements_per_minute_to_ban` 550, `max_clock_offset_allowed_before_warn_seconds` 10 (ban 40), `strict_gid_checks_on_android` 0, `strict_mac_checks_on_win` 0, `strict_sid_checks_on_win` 1 |
| logging | `log_cache_timer` 1000, `logon_log_cache_timer` 10000 |

Most useful to a private server: `max_clients_per_world` 65, `client_cutoff_to_hide_messages` 16,
`broadcast_cost` 0.60, `max_distance_to_use_tile` 10, the punch and movement rate limits, `spawn_min/max_seconds`.

### 4.3 `goal_definitions.txt` (C for the format read from the file; the loader code was not audited, U)

Daily "Life Goals" pool. One goal per line (523 data lines), `#` comments; new goals are only appended because
accounts store the line index. Slots 0 and 1 are `NONE` placeholders (1 = gave up on the goal today).

`minLevel|maxLevel|TYPE|amount[|item name]` : the level pair is the Awesomeness range (0-100) in which the
goal may be offered, `amount` the count needed, the item name applies to BRING.

| type | rows | amounts (first → last) | starts at awesomeness |
|---|---|---|---|
| HARVEST_RARITY | 13 | 400 → 80000 | 0 |
| PLANT_RARITY | 13 | 200 → 10000 | 0 |
| SMASH | 13 | 100 → 5000 | 0 |
| SMASH_RARITY | 13 | 1000 → 50000 | 0 |
| XP | 20 | 100 → 20000 | 0 |
| KILL | 19 | 10 → 350 | 10 |
| TOKENS | 7 | 1 → 5 | 40 |
| COLLECT | 9 | 5 → 800 | 20 |
| SURGERY | 8 | 1 → 40 | 30 |
| CRIMINAL | 9 | 1 → 25 | 25 |
| GEIGER | 8 | 1 → 20 | 30 |
| CRYSTAL | 5 | 1 → 10 | 60 |
| FISHING | 9 | 20 → 2000 | 20 |
| GHOSTS 7, FIRE 9, PETBATTLE 5, WOLFWORLD 6, SEWING 6, LOBSTER 7, FORGE 5, CHEMSYNTH 7, COOKING 4 | | not tabulated | |
| BRING | 319 | gems; World Locks from 40; 200 of a common item (rarity 1-40) per 10 levels; rare items (rarity 41-90); one super-rare item from 60 | 0 |

### 4.4 `detailed_stats.txt`

Operational statistics written by the live service. Nothing to implement.

## 5. Store

### 5.1 Data model (C, `StoreDB::Init @ 007dc660`, `StoreItem::StoreItem @ 007ea5b0`)

139 `StoreItem` records (0x70 bytes): code name, title, description, button texture (default
`interface/large/store_buttons.rttex`) with frame x/y, payload list, enabled flag
(`StoreDB::DisableItemByName @ 007da710` serves config `disable_store_item|<code>`), USD price and gem amount
for real-money products, and the price. **Price > 0 is gems, price < 0 is Growtokens (item 1486)**, 0 = menu
button or real-money product.

Payload entry (0x18 bytes): `type, itemId, count, extra, rarityMin, rarityMax`.

| type | meaning | status |
|---|---|---|
| 0 | fixed item × count; `extra` > 0 = backpack slots to add | C |
| 1 | `count` random seeds with rarity in [min, max] | C |
| 2 | `count` random clothing items with rarity in [min, max] | C |
| 3 | valentine assortment | I |
| 4 | Growganoth gift | I |
| 5 | surgical tools × n | I |
| 6, 7 | superhero / variant pick starting at the given id | I |
| 9 | random fashion item | I |

Decoded for the receipt by `ClientStore::ConvertPayloadToList @ 005df080`, granted by
`ClientStore::GivePlayerStuffHeBought @ 005dd880`.

### 5.2 Requests and script (C for strings; framing is historical)

- Client text packet `action|buy` with `item|<code>` → `ClientStore::OnPurchaseItem @ 005e2c30`. It first calls
  `ClientStore::GoToPage @ 005e1f30`: codes `main`, `iap`, `locks`, `itempack`, `bigitems`, `weather`, `token`
  and the menu buttons `iap_menu`, `locks_menu`, `itempack_menu`, `bigitems_menu`, `weather_menu`,
  `token_menu` navigate instead of buying. The store opens through
  `ClientStore::OnRequestStoreDialog @ 005dfb80`; `action|killstore` → `OnKillStoreDialog @ 005e1db0`.
- Server → client: variant call `OnStoreRequest` with a script. Page builders: `OnRequestLocksPage @ 005d82b0`,
  `OnRequestWeatherPage @ 005d8ff0`, `OnRequestItemPackPage @ 005d9b90`, `OnRequestBigItemsPage @ 005db9e0`,
  `OnRequestIAPDialog @ 005dcac0`, `OnRequestTokenPage @ 005ddd60`.
  - First line `set_description_text|...`. Main: `` Welcome to the `2Growtopia Store``!  Tap the item you'd like more info on.`o  ``
    plus a supporter hint. Locks: `` `2Locks And Stuff!``  Tap the item you'd like more info on, or BACK to go back. ``
    Token: `` `2Spend your Growtokens!`` (You have `5N``) You earn Growtokens from Crazy Jim and Sales-Man. Tap the item you'd like more info on, or BACK to go back. ``
  - One line per item from `StoreDB::GetItemBuildoScriptByCodeName @ 007db3e0`:
    `add_button|<code>|<title>|<texture>|<description>|<frameX>|<frameY>|<price>|` (order of the three numbers I).
    Our fixture already uses this shape.
  - Sub pages end with `set_back_target|main`.
- Purchase result: variant call `OnStorePurchaseResult`:
  - success: `` You've purchased <title> for `$<price>`` Gems.\nYou have `$<left>`` Gems left. `` then
    `` \n\n`5Received: ``<list> `` and `audio/piano_nice.wav`; token items say `Growtokens.` / `Growtokens left.`
  - `` You can't afford <title>!  You're `$<n>`` Gems short. `` (or `Growtokens short.`), `audio/bleep_fail.wav`
  - `You'll need <n> slots free to buy that! You have <m> slots.`
  - `You can't fit all that in your backpack!`
  - `You'd better drop some items before buying more stuff, you're carrying a lot!`
  - `Your backpack can't be expanded anymore or it will technically become a tent.`
- Validation order (C): unknown code is logged (`Error, %s tried to buy %s`) and ignored; price < 0 needs that
  many of item 1486; otherwise gems ≥ price; then slot and stack room for every payload entry; then deduct,
  grant, and raise the "gems spent" achievement family.

### 5.3 Backpack upgrade (C, `StoreItem::GetGemCost @ 007da660`)

`upgrade_backpack`: `price = 100 + 100 × ((slots − 16) / 10)²` with integer division, +10 slots per purchase,
start 16, maximum 196 (18 upgrades). 16→26 costs 100, 26→36 200, 36→46 500, 46→56 1000, 186→196 29000;
all 18 together 180,300 gems. The button is hidden once `slots + 10 ≥ 197`.

### 5.4 Catalogue (C; item names from the reference `item_definitions.txt`)

Contents `N× id name`. `typeN(...)` are the special payload types of 5.1. Button = texture name and frame.

**Page `main (direct buttons)`**

| code | title | price (gems) | contents | button |
|---|---|---|---|---|
| cosmic_cape | `oCosmic Cape`` | 200000 | 1× 3144 Cosmic Cape | store_buttons16 0,6 |
| itemomonth | `oItem Of The Month`` | 200000 | 1× 5318 Winterfest Calendar - 2017; 1× 5322 Zephyr Helm | store_buttons16 0,3 |
| balloon_pack | `oBalloon Warz Pack`` | 25000 | 1× 4830 Balloon-O-Matic; 50× 4844 Small War Balloon; 20× 4846 Medium War Balloon; 5× 4848 Large War Balloon; 1× 4882 Towel Rack Checkpoint | store_buttons16 0,7 |
| weather_backgd | `oWeather Machine - Background`` | 150000 | 1× 5000 Weather Machine - Background | store_buttons17 0,1 |
| antigravity_generator | a `oAntigravity Generator`` | 450000 | 1× 4992 Antigravity Generator | store_buttons17 0,3 |
| apocalypse | `oWeather Machine - Apocalypse`` | 150000 | 1× 4486 Weather Machine - Apocalypse | store_buttons16 0,2 |
| valentines | `oValentine's Goodies`` | 5000 | type3(n=5) | store_buttons2 0,4 |
| weather_snowy | `oWeather Machine - Snowy`` | 10000 | 1× 1364 Weather Machine - Snowy | store_buttons8 0,2 |
| polar_bear | `oPolar Bear Leash`` | 40000 | 1× 1394 Polar Bear Leash | store_buttons8 0,3 |
| ice_horse | `oIce Horse`` | 40000 | 1× 2214 Ice Horse | store_buttons12 0,2 |
| snow_rod | `oMighty Snow Rod`` | 30 Growtokens | 1× 2218 Mighty Snow Rod | store_buttons12 0,4 |
| riding_raven | `oRiding Raven`` | 150000 | 1× 4184 Riding Raven | store_buttons16 0,1 |
| growganoth | `oGift of Growganoth`` | 500 | type4(n=1) | store_buttons7 0,1 |
| spirit_hat | `oSpiritual Resonator`` | 40000 | 1× 1180 Spiritual Resonator | store_buttons7 0,0 |
| party_box | `oParty-In-A-Box`` | 5000 | 1× 2306 Party-In-A-Box | store_buttons12 0,3 |
| harvest_pack | `oHarvest Pack`` | 20000 | 1× 1060 Harvest Moon Blast; 1× 1058 Harmony Mooncake; 1× 1094 Peace Mooncake; 1× 1098 Prosperity Mooncake; 1× 1096 Longevity Mooncake; 1× 1828 Balance Mooncake | store_buttons6 0,4 |
| solar_collector | `oSolar Collector`` | 5000 | 1× 3078 Solar Collector | store_buttons14 0,3 |
| summer_pack | `oBeach Blast Bingo`` | 15000 | 1× 830 Beach Blast; 100× 834 Fireworks; 1× 836 Summer Surprise | store_buttons4 0,7 |
| pinata_whistle | `oPiñata Whistle`` | 5000 | 1× 722 Pinata Whistle | store_buttons4 0,2 |
| easter_pack | `oEaster Basket`` | 5000 | 20× 611 Bunny Egg Seed; 1× 502 Pastel Suit; 1× 500 Pastel Pants; 1× 508 Wicker Basket; 1× 506 Bunny Ears; 1× 504 Bunny Mask; 1× 524 Bunny Tail; 1× 498 Hippie Sandals | store_buttons3 0,7 |
| riding_bee | `oRiding Bumblebee`` | 150000 | 1× 3442 Riding Bumblebee | store_buttons15 0,0 |
| stpats_pack | `oSt. Patrick's Pack`` | 5000 | 1× 530 Orange Beard; 1× 536 Leprechaun Suit; 1× 538 Leprechaun Shoes; 1× 534 Green Pants; 1× 532 Leprechaun Hat; 1× 542 Pot O' Gold; 6× 540 Green Beer | store_buttons3 0,1 |

**Page `locks`**

| code | title | price (gems) | contents | button |
|---|---|---|---|---|
| small_lock | a `oSmall Lock`` | 50 | 1× 202 Small Lock | store_buttons 1,3 |
| big_lock | a `oBig Lock`` | 200 | 1× 204 Big Lock | store_buttons 1,1 |
| huge_lock | a `oHuge Lock`` | 500 | 1× 206 Huge Lock | store_buttons 0,4 |
| builders_lock | a `oBuilder's Lock`` | 50000 | 1× 4994 Builder's Lock | store_buttons17 0,2 |
| world_lock | a `oWorld Lock`` | 2000 | 1× 242 World Lock | store_buttons 0,7 |
| upgrade_backpack | an `0Upgrade Backpack`` (`w10 Slots``) | 100 | +10 backpack slots | store_buttons 0,1 |
| grow_spray | a `o5-pack of Grow Spray Fertilizer`` | 200 | 5× 228 Grow Spray Fertilizer | store_buttons 0,6 |
| deluxe_grow_spray | `oDeluxe Grow Spray Fertilizer`` | 900 | 1× 1778 Deluxe Grow Spray | store_buttons11 0,2 |
| signal_jammer | a `oSignal Jammer`` | 2000 | 1× 226 Signal Jammer | store_buttons 1,6 |
| zombie_jammer | `oZombie Jammer`` | 15000 | 1× 1278 Zombie Jammer | store_buttons7 0,5 |
| punch_jammer | `oPunch Jammer`` | 15000 | 1× 1276 Punch Jammer | store_buttons7 0,4 |
| rename | `oBirth Certificate`` | 20000 | 1× 1280 Birth Certificate | store_buttons7 0,6 |
| change_addr | `oChange of Address`` | 20000 | 1× 2580 Change of Address | store_buttons12 0,6 |
| door_mover | `oDoor Mover`` | 5000 | 1× 1404 Door Mover | store_buttons8 0,6 |
| vending_machine | `oVending Machine`` | 8000 | 1× 2978 Vending Machine | store_buttons13 0,6 |

**Page `itempack`**

| code | title | price (gems) | contents | button |
|---|---|---|---|---|
| door_pack | the `oDoor And Sign Hello Pack`` | 15 | 1× 12 Door; 1× 20 Sign | store_buttons 0,3 |
| basic_splice | a `oBasic Splicing Kit`` | 200 | 10× 11 Rock Seed; 10× random seed rarity 2–2 | store_buttons2 0,3 |
| 5seed | a `oSmall Seed Pack`` | 100 | 4× random seed rarity 2–12; 1× random seed rarity 13–21 | store_buttons 1,4 |
| rare_seed | a `oRare Seed Pack`` | 500 | 5× random seed rarity 13–60 | store_buttons 1,7 |
| clothes | a `oClothes Pack`` | 50 | 3× random clothing rarity 2–10 | store_buttons2 0,0 |
| rare_clothes | a `oRare Clothes Pack`` | 500 | 3× random clothing rarity 11–60 | store_buttons2 0,1 |
| gang_pack | `oGangland Style`` | 5000 | 1× 462 Fedora; 1× 464 Dame's Fedora; 1× 466 Pinstripe Suit; 1× 468 Pinstripe Pants; 1× 470 Cigar; 1× 472 Tommygun; 1× 474 Flapper Headband; 1× 476 Flapper Dress; 10× 478 Art Deco Block; 1× 480 Victrola | store_buttons2 0,6 |
| race_pack | `oRacing Action Pack`` | 3500 | 2× 410 Checkpoint; 2× 482 Big Old Sideways Arrow; 1× 484 Big Old Up Arrow; 1× 486 Big Old Down Arrow; 1× 488 Blue Wristband; 1× 490 Blue Headband; 1× 492 Red Sportsball Jersey; 1× 494 Red Sweatpants; 1× 496 Air Robinsons; 1× 428 Race Start Flag; 1× 430 Race End Flag | store_buttons2 0,7 |
| music_pack | `oComposer's Pack`` | 5000 | 20× 412 Sheet Music: Blank; 20× 420 Sheet Music: Piano Note; 20× 414 Sheet Music: Bass Note; 20× 426 Sheet Music: Drums; 5× 422 Sheet Music: Sharp Piano; 5× 424 Sheet Music: Flat Piano; 5× 416 Sheet Music: Sharp Bass; 5× 418 Sheet Music: Flat Bass | store_buttons3 0,0 |
| fantasy_pack | `oFantasy Pack`` | 5000 | 1× 583 Wizard Hat Seed; 1× 600 Wizard's Robe; 1× 604 Golden Sword; 1× 594 Elvish Longbow; 10× 606 Barrel; 3× 608 Tavern Sign; 3× 596 Treasure Chest; 3× 598 Dragon Gate | store_buttons3 0,6 |
| school_pack | `oEducation Pack`` | 5000 | 10× 650 Chalkboard; 3× 652 School Desk; 20× 654 Red Bricks; 1× 658 Bulletin Board; 10× 670 Pencil; 1× 672 Growtopia Lunchbox; 1× 674 Grey Hair Bun; 1× 676 Apple | store_buttons4 0,0 |
| dungeon_pack | `oDungeon Pack`` | 10000 | 20× 680 Grimstone; 20× 682 Blackrock Wall; 20× 684 Iron Bars; 3× 686 Jail Door; 3× 688 Skeleton; 1× 690 Headsman's Axe; 1× 694 Worthless Rags; 5× 696 Torch; 1× 692 Iron Mask | store_buttons4 0,1 |
| zombie_pack | `oZombie Defense Pack`` | 10000 | 1× 768 Sawed-Off Shotgun; 1× 790 Combat Vest; 1× 788 Zombie-Stompin' Boots; 3× 774 Traffic Barricade; 1× 786 Military Radio; 1× 782 Antidote; 3× 776 Toxic Waste Barrel; 3× 780 Biohazard Sign; 3× 784 Tombstone; 1× 764 g-Virus | store_buttons4 0,4 |
| vegas_pack | `oVegas Pack`` | 20000 | 10× 740 Neon Lights; 1× 743 Card Block - Spade Seed; 1× 1582 Pink Cadillac; 4× 752 Flipping Coin; 1× 456 Dice Block; 1× 754 Gambler's Visor; 1× 756 Slot Machine; 1× 758 Roulette Wheel; 1× 794 Showgirl Headdress; 1× 796 Showgirl Top; 1× 798 Showgirl Leggings | store_buttons4 0,5 |
| farm_pack | `oFarm Pack`` | 15000 | 1× 866 Cow; 1× 872 Chicken; 10× 880 Wheat; 10× 884 Barn Block; 10× 888 Red Wood Wall; 1× 886 Barn Door; 1× 890 Straw Hat; 1× 892 Overalls; 1× 894 Pitchfork; 1× 896 Farmgirl Hair; 1× 898 Dear John Tractor | store_buttons5 0,0 |
| science_pack | `oMad Science Kit`` | 5000 | 1× 928 Science Station; 1× 912 Laboratory; 1× 772 Lab Coat; 1× 770 Combover; 1× 904 Ze Goggles; 5× 916 Chemical R; 10× 914 Chemical G; 5× 924 Chemical Y; 5× 920 Chemical B; 5× 918 Chemical P; 1× 930 Death Ray | store_buttons5 0,3 |
| city_pack | `oCity Pack`` | 8000 | 10× 994 Sidewalk; 3× 986 Street Sign; 3× 992 Streetlamp; 10× 990 Gothic Building; 10× 996 Tenement Building; 10× 998 Fire Escape; 3× 988 Gargoyle; 10× 1004 Hedge; 1× 1002 Fire Hydrant; 1× 1006 Blue Mailbox; 1× 1008 ATM Machine | store_buttons6 0,0 |
| west_pack | `oWild West Pack`` | 8000 | 1× 1022 Cowboy Hat; 1× 1030 Cowboy Boots; 1× 1024 War Paint; 1× 1026 Face Bandana; 1× 1028 Sheriff's Vest; 1× 1036 Layer Cake Dress; 1× 1034 Corset; 1× 1032 Kansas Curls; 10× 1038 Western Building; 1× 1040 Saloon Doors; 5× 1042 Western Banner; 1× 1044 Buffalo; 10× 1046 Rustic Fence; 1× 1048 Campfire; 1× 1020 Parasol; 1× 1016 Six Shooter | store_buttons6 0,2 |
| astro_pack | `oAstro Pack`` | 5000 | 1× 1140 Astronaut Pack; 1× 1148 Astronaut Helmet; 1× 1142 Space Suit; 1× 1144 Space Pants; 1× 1146 Moon Boots; 1× 1128 Rocket Thruster; 1× 1130 Solar Panel; 6× 1154 Space Connector; 1× 1160 Porthole; 1× 1162 Forcefield; 1× 1164 Compu Panel; 1× 1152 Zorbnik DNA | store_buttons6 0,6 |
| surgical_kit | `oSurgical Kit`` | 12000 | 1× 1240 Heart Monitor; 1× 1256 Hospital Bed; type5(1258 Surgical Sponge, n=5); type5(1260 Surgical Scalpel, n=5); type5(1262 Surgical Anesthetic, n=5); type5(1264 Surgical Antiseptic, n=5); type5(1266 Surgical Antibiotics, n=5); type5(1268 Surgical Splint, n=5); type5(1270 Surgical Stitches, n=5); type5(4308 Surgical Pins, n=5); type5(4310 Surgical Transfusion, n=5); type5(4312 Surgical Defibrillator, n=5); type5(4314 Surgical Clamp, n=5); type5(4316 Surgical Ultrasound, n=5); type5(4318 Surgical Lab Kit, n=5) | store_buttons7 0,2 |
| prehistoric_pack | `oPrehistoric Pack`` | 5000 | 1× 1330 Caveman Club; 1× 1338 Cavewoman Hair; 1× 1334 Caveman Hair; 1× 1332 Sabertooth-Skin Toga; 1× 1340 Fuzzy Bikini Top; 1× 1342 Fuzzy Bikini Bottom; 10× 1322 Cliffside; 5× 1324 Rock Platform; 1× 1326 Cave Entrance; 3× 1328 Prehistoric Palm; 1× 1336 Sabertooth Growtopian | store_buttons8 0,0 |
| shop_pack | `oShop Pack`` | 10000 | 4× 1422 Display Box; 1× 1426 For Sale Sign; 1× 1428 Gem Sign; 1× 1432 Exclamation Sign; 1× 1430 Shop Sign; 1× 1446 Open Sign; 1× 1434 Cash Register; 1× 1420 Mannequin; 1× 1436 Security Camera | store_buttons8 0,7 |
| home_pack | `oHome Pack`` | 5000 | 1× 1448 Television; 4× 1450 Couch; 2× 1480 Window Curtains; 1× 1482 Wall Clock; 1× 1472 Microwave; 1× 1454 Meaty Apron; 1× 1476 Ducky Pajama Pants; 1× 1478 Ducky Pajama Top; 1× 1474 Eggs Benedict | store_buttons9 0,6 |
| cinema_pack | `oCinema Pack`` | 6000 | 1× 1588 Clapboard; 1× 1592 Black Beret; 1× 1590 3D Glasses; 6× 1594 Theater Curtain; 6× 1598 Marquee Block; 1× 1600 Director's Chair; 4× 1604 Theater Seat; 6× 1606 Movie Screen; 1× 1608 Movie Camera; 1× 1596 GHX Speaker | store_buttons10 0,2 |
| adventure_pack | `oAdventure Pack`` | 20000 | 4× 1682 Gateway To Adventure; 4× 1684 Path Marker; 1× 4704 Adventure Brazier; 4× 4706 Adventure Barrier; 1× 1694 Adventure Item - Rope; 1× 1702 Adventure Item - Torch; 1× 1696 Adventure Item - Key; 1× 1698 Adventure Item - Golden Idol; 1× 1692 Adventuring Mustache; 1× 1704 Explorer's Ponytail; 1× 1706 Lazy Cobra; 1× 4780 Adventurer's Sling Bag | store_buttons10 0,7 |
| rockin_pack | `oRockin' Pack`` | 9999 | 1× 1710 Keytar; 1× 1712 Bass Guitar; 1× 1714 Tambourine; 1× 1718 Starchild Makeup; 1× 1732 Rockin' Headband; 1× 1722 Leopard Leggings; 1× 1720 Shredded T-Shirt; 1× 1724 Drumkit; 6× 1728 Stage Support; 6× 1730 Mega Rock Speaker; 6× 1726 Rock N' Roll Wallpaper | store_buttons11 0,0 |
| game_pack | `oGame Pack`` | 50000 | 1× 1660 Game Generator; 4× 1616 Staging Platform; 4× 1618 Game Block; 4× 1622 Game Flag; 4× 1656 Game Grave; 4× 1658 Game Goal | store_buttons10 0,6 |
| superhero | `oSuperhero Pack`` | 8000 | type7(2134 Superhero Mask - Red, n=1); type7(2074 Super Shirt - Red, n=1); type7(2122 Heroic Boots - Red, n=1); type7(2098 Heroic Tights - Red, n=1); type7(2158 Super Cape - Red, n=1); type6(2194 Super Logo - Skull, n=1); 1× 2208 Phone Booth | store_buttons12 0,0 |
| crime_wave | `oCrime Wave`` | 5000 | 1× 2382 Crime Wave | store_buttons12 0,5 |
| fashion_pack | `oFashion Pack`` | 4000 | type9(n=3); 3× 2708 Jade Block; 1× 2646 Spotlight | store_buttons13 0,0 |
| sportsball_pack | `oSportsball Pack`` | 15000 | 2× 2896 Basketball Hoop; 2× 2898 Sporty Goal; 5× 2892 Stadium; 5× 2894 Crowded Stadium; 1× 2902 Football Helmet; 1× 2904 Growies Cap; type10(n=1) | store_buttons13 0,1 |
| fishin_pack | `oFishin' Pack`` | 10000 | 1× 2912 Fishing Rod; 1× 3044 Tackle Box; 10× 3004 Fish Tank; 1× 3002 Fish Tank Port; 5× 2914 Wiggly Worm | store_buttons14 0,0 |
| firefighter | `oFirefighter Pack`` | 10000 | 1× 3048 Firefighter Helmet - Yellow; 1× 3056 Firefighter Pants - Yellow; 1× 3060 Firefighter Jacket - Yellow; 1× 3052 Firefighter Boots; 1× 3066 Fire Hose; 1× 3072 Firehouse | store_buttons14 0,1 |
| steampack | `oSteampack`` | 20000 | 10× 3260 Steam Tubes; 2× 3270 Steam Stomper; 2× 3282 Steam Organ; 2× 3280 Steam Valve; 2× 3284 Steam Vent; 1× 3292 Steampunk Top Hat | store_buttons14 0,6 |
| paintbrush | `oPainter's Pack`` | 30000 | 1× 3494 Paintbrush; type6(3478 Paint Bucket - Red, n=1) | store_buttons15 0,1 |
| boo_pack | `oB.O.O. Training Pack`` | 10000 | 1× 3710 Spectral Goggles; 1× 3716 Neutron Gun; 1× 3714 Neutron Pack; 10× 3720 Ghost Jar | store_buttons15 0,4 |
| paleo_kit | `oPaleontologist's Kit`` | 20000 | 5× 4132 Fossil Brush; 1× 3932 Rock Hammer; 1× 3934 Rock Chisel; 1× 4128 Blue Hardhat; 1× 3938 Fossil Prep Station | store_buttons16 0,0 |
| chemsynth | `oChemsynth Pack`` | 10000 | 1× 4430 Chemsynth Processor; 10× 4432 Chemsynth Tank; 1× 4436 Chemsynth Replicator; 1× 4438 Chemsynth Catalyst; 1× 4440 Chemsynth Solvent; 1× 4434 Chemsynth Centrifuge; 1× 4442 Chemsynth Stirrer | store_buttons16 0,4 |

**Page `bigitems`**

| code | title | price (gems) | contents | button |
|---|---|---|---|---|
| nyan_hat | `oTurtle Hat`` | 25000 | 1× 574 Turtle Hat | store_buttons3 0,2 |
| tiny_horsie | `oTiny Horsie`` | 25000 | 1× 592 Tiny Horsie | store_buttons3 0,5 |
| star_ship | `oPleiadian Star Ship`` | 25000 | 1× 760 Pleiadian Star Ship | store_buttons4 0,3 |
| dragon_hand | `oDragon Hand`` | 50000 | 1× 900 Dragon Hand | store_buttons5 0,1 |
| corvette | `oLittle Red Corvette`` | 25000 | 1× 766 Little Red Corvette | store_buttons6 0,1 |
| stick_horse | `oStick Horse`` | 25000 | 1× 1012 Stick Horse | store_buttons6 0,3 |
| ambulance | `oAmbulance`` | 25000 | 1× 1272 Ambulance | store_buttons7 0,3 |
| raptor | `oRiding Raptor`` | 25000 | 1× 1320 Riding Raptor | store_buttons7 0,7 |
| owl | `oMid-Pacific Owl`` | 30000 | 1× 1540 Mid-Pacific Owl | store_buttons10 0,1 |
| unicorn | `oUnicorn Garland`` | 50000 | 1× 1648 Unicorn Garland | store_buttons10 0,4 |
| starboard | `oStarBoard`` | 30000 | 1× 1740 StarBoard | store_buttons11 0,1 |
| motorcycle | `oGrowley Motorcycle`` | 50000 | 1× 1950 Growley Motorcycle | store_buttons11 0,6 |
| geiger | `oGeiger Counter`` | 25000 | 1× 2204 Geiger Counter | store_buttons12 0,1 |
| monkey_on_back | `oMonkey On Your Back`` | 50000 | 1× 2900 Monkey On Your Back | store_buttons13 0,2 |
| carrot_sword | `oCarrot Sword`` | 15000 | 1× 2908 Carrot Sword | store_buttons13 0,3 |
| red_bicycle | `oRed Bicycle`` | 30000 | 1× 2974 Red Bicycle | store_buttons13 0,5 |
| fire_truck | `oFire Truck`` | 50000 | 1× 3068 Fire Truck | store_buttons14 0,2 |
| pet_slime | `oPet Slime`` | 100000 | 1× 3166 Pet Slime | store_buttons14 0,4 |
| silkworm | `oSilkworm`` | 7000 | 1× 3316 Silkworm | store_buttons14 0,7 |
| antigravity_generator | a `oAntigravity Generator`` | 450000 | 1× 4992 Antigravity Generator | store_buttons17 0,3 |

**Page `weather`**

| code | title | price (gems) | contents | button |
|---|---|---|---|---|
| weather_sunny | `oWeather Machine - Sunny`` | 1000 | 1× 932 Weather Machine - Sunny | store_buttons5 0,5 |
| weather_night | `oWeather Machine - Night`` | 10000 | 1× 934 Weather Machine - Night | store_buttons5 0,6 |
| weather_arid | `oWeather Machine - Arid`` | 10000 | 1× 946 Weather Machine - Arid | store_buttons5 0,7 |
| weather_rainy | `oWeather Machine - Rainy City`` | 10000 | 1× 984 Weather Machine - Rainy City | store_buttons6 0,5 |
| weather_warp | `oWeather Machine - Warp Speed`` | 10000 | 1× 1750 Weather Machine - Warp Speed | store_buttons11 0,3 |
| mars_blast | `oMars Blast`` | 15000 | 1× 1136 Mars Blast | store_buttons6 0,7 |
| thermo_blast | `oThermonuclear Blast`` | 15000 | 1× 1402 Thermonuclear Blast | store_buttons8 0,5 |
| undersea_blast | `oUndersea Blast`` | 15000 | 1× 1532 Undersea Blast | store_buttons9 0,7 |
| cave_blast | `oCave Blast`` | 30000 | 1× 3562 Cave Blast | store_buttons15 0,2 |
| weather_stuff | `oWeather Machine - Stuff`` | 50000 | 1× 3832 Weather Machine - Stuff | store_buttons15 0,6 |
| weather_jungle | `oWeather Machine - Jungle`` | 20000 | 1× 4776 Weather Machine - Jungle | store_buttons16 0,5 |
| weather_backgd | `oWeather Machine - Background`` | 150000 | 1× 5000 Weather Machine - Background | store_buttons17 0,1 |

**Page `token`**

| code | title | price (gems) | contents | button |
|---|---|---|---|---|
| challenge_timer | `oChallenge Timer`` | 5 Growtokens | 1× 3804 Challenge Timer | store_buttons15 0,5 |
| xp_potion | `oExperience Potion`` | 10 Growtokens | 1× 1488 Experience Potion | store_buttons9 0,2 |
| megaphone | `oMegaphone`` | 10 Growtokens | 1× 2480 Megaphone | store_buttons15 0,7 |
| mini_mod | `oMini-Mod`` | 20 Growtokens | 1× 4758 Mini-Mod | store_buttons17 0,0 |
| derpy_star | `oDerpy Star Block`` | 30 Growtokens | 1× 1628 Derpy Star Block | store_buttons10 0,3 |
| dirt_gun | `oBLYoshi's Free Dirt`` | 40 Growtokens | 1× 2876 BLYoshi's Free Dirt | store_buttons13 0,4 |
| nothingness | `oWeather Machine - Nothingness`` | 50 Growtokens | 1× 1490 Weather Machine - Nothingness | store_buttons9 0,3 |
| spike_juice | `oSpike Juice`` | 60 Growtokens | 1× 1662 Spike Juice | store_buttons10 0,5 |
| doodad | `oDoodad`` | 75 Growtokens | 1× 1492 Doodad | store_buttons9 0,5 |
| crystal_cape | `oCrystal Cape`` | 90 Growtokens | 1× 1738 Crystal Cape | store_buttons11 0,5 |
| focused_eyes | `oFocused Eyes`` | 100 Growtokens | 1× 1204 Focused Eyes | store_buttons9 0,4 |
| grip_tape | `oGrip Tape`` | 100 Growtokens | 1× 3248 Grip Tape | store_buttons14 0,5 |
| night_vision | `oNight Vision Goggles`` | 110 Growtokens | 1× 3576 Night Vision Goggles | store_buttons15 0,3 |
| muddy_pants | `oMuddy Pants`` | 125 Growtokens | 1× 2584 Muddy Pants | store_buttons12 0,7 |
| piranha | `oCuddly Piranha`` | 150 Growtokens | 1× 1534 Cuddly Piranha | store_buttons10 0,0 |
| puddy_leash | `oPuddy Leash`` | 180 Growtokens | 1× 2032 Puddy Leash | store_buttons11 0,7 |
| golden_axe | `oGolden Pickaxe`` | 200 Growtokens | 1× 1438 Golden Pickaxe | store_buttons9 0,1 |
| puppy_leash | `oPuppy Leash`` | 200 Growtokens | 1× 1742 Puppy Leash | store_buttons11 0,4 |
| diggers_spade | `oDigger's Spade`` | 200 Growtokens | 1× 2952 Digger's Spade | store_buttons13 0,7 |

**Page `iap`**

| code | title | price (gems) | contents | button |
|---|---|---|---|---|
| gems_bag | Bag o' Gems (`w5,000 Gems``) | $0.99 → 5000 gems |  | store_buttons 1,0 |
| gems_chest | Chest o' Gems (`w12,000 Gems``) | $1.99 → 12000 gems |  | store_buttons 0,5 |
| gems_fountain | Gem Fountain (`w40,000 Gems``) | $4.99 → 40000 gems |  | store_buttons2 0,2 |
| gems_rain | It's Rainin' Gems (`w100,000 Gems``) | $9.99 → 100000 gems |  | store_buttons 1,5 |
| gem_xmas17_bundle | Holiday Pack | $14.99 → 160000 gems |  | store_buttons17 0,4 |

**Defined in `StoreDB::Init` but not placed on a page by the page builders read here** (menu buttons, disabled or seasonal)

| code | title | price (gems) | contents |
|---|---|---|---|
| tapjoy | Earn Free Gems | — |  |
| iap_menu | Buy Gems | — |  |
| itempack_menu | Item Packs | — |  |
| locks_menu | Locks And Stuff | — |  |
| gems_paypal10 | Paypal Gem Pile (`w20,000 Gems``) | $10.00 → 20000 gems |  |
| bigitems_menu | Awesome Items | — |  |
| weather_menu | Weather Machines | — |  |
| video_tapjoy | Watch Videos For Gems | — |  |
| winter_gifts | `oWinter Gifts`` | 1000 | 8× 1360 Winter Gift |
| token_menu | Growtoken Items | — |  |

### 5.5 Real-money path (C, brief; out of scope by project rules)

`PurchaseFromTextFile::ProcessTextFile @ 00813880` replays `unrestored_transactions.txt`:
`ProcessIAP @ 00813370` (fields `id|`, `type|`, `count|`) and `ProcessTJ @ 00813180` (Tapjoy, `count|`,
`extra|`) credit gems to accounts. `StoreDB::OnBoughtItem @ 007e90d0` credits IAP gems, updates
`MoneySpentToday` / `MoneySpentTotal`, grants Supporter on any purchase and Super Supporter at 25 USD total.
`HolidayAdjustGemPurchase @ 0073c240` applies holiday gem bonuses.

## 6. Achievements

### 6.1 Rules (C unless marked)

- `AchievementSystem::AchievementSystem @ 0087d8f0` builds 100 `AchievementItem` rows (0x28 bytes): name,
  description (shown as "earned for <description>"), goal, previous-tier id, tier byte (I: 0 bronze, 1 silver,
  2 gold, 3 special), prize item id, two more ints (U).
- Per player `AchievementManager` keeps one int per id: progress, or -2 once earned.
  `GetCredit(client, id, n) @ 008817f0` adds n; `GetCreditMax @ 00881a70` raises progress to n;
  `GetCreditBitwise @ 00881930` ORs bits.
- On reaching the goal: mark earned, **+100 XP**, `GameClient::AchievementFX @ 0052ee30` (world console
  `` <name> `5earned the achievement "<title>"!`` ``, own text `You got the achievement "<title>"!`,
  `audio/achievement.wav`). No gem reward.
- Prize items: `AchievementManager::GivePrizeItem @ 008812e0`, console
  `` For achieving `#<title>``, you got a `2<item>``! ``. Only ids 28, 70 and 84 have one.
- `AchievementManager::RetroactiveCheck @ 00882990` re-evaluates at login (not read in detail).
- Routing `AchievementManager::AchievementEvent(client, event, n) @ 00881bc0`. Each event feeds the three tiers
  of one family. The event meaning is inferred from the family, except 3 and 6 which were seen at the call site.

| event | meaning | achievement ids | credit |
|---|---|---|---|
| 0 | block smashed (I) | 6, 7, 8 | add |
| 1 | block placed (I) | 0, 1, 2 | add |
| 2 | tree harvested (I) | 3, 4, 5 | add |
| 3 | gem balance after a gain (C, `GameClient::ModGems @ 005348a0`) | 9, 10, 11 | max |
| 4 | gems spent (I) | 12, 13, 14 | max |
| 5 | item trashed (I) | 15, 16, 17 | add |
| 6 | consumable used (C, `ConsumableConsume`) | 18, 19, 20 | add |
| 7 | backpack size (I) | 21, 22, 23 | max |
| 8 | player level (I) | 27, 28, 29 | max |
| 9 | players in world (I) | 31, 32, 33 | max |
| 10 | world rank: 1 → 36, ≤ 100 → 35, ≤ 1000 → 34 (I) | 34, 35, 36 | max |
| 11 | mixing (I) | 41, 42, 43 | add |
| 12 | provider collected (I) | 38, 39, 40 | add |
| 13 | family 49-51 | 49, 50, 51 | add |
| 14 | legendary quest step (I) | 67, 68, 69 | max |
| 15 | family 80-81 (radiation) | 80, 81 | add |
| 16 | family 85-86 (crime) | 85, 86 | add |

All other ids are credited directly by their feature code.

### 6.2 Achievement table (C)

`flag` shows the two unresolved ints.
| id | name | earned for | goal | previous tier | tier | prize item | flag |
|---|---|---|---|---|---|---|---|
| 0 | Builder | placing 100 blocks of any type. | 100 |  | 0 |  | /0 |
| 1 | Pro Builder | placing 1,000 blocks of any type. | 1000 | 0 | 1 |  | /0 |
| 2 | Expert Builder | placing 100,000 blocks of any type. | 100000 | 1 | 2 |  | /0 |
| 3 | Farmer | harvesting 100 trees. | 100 |  | 0 |  | /0 |
| 4 | Farmer In The Dell | harvesting 1,000 trees. | 1000 | 3 | 1 |  | /0 |
| 5 | Farmasaurus Rex | harvesting 100,000 trees. | 100000 | 4 | 2 |  | /0 |
| 6 | Demolition | smashing 100 blocks. | 100 |  | 0 |  | /0 |
| 7 | Wrecking Crew | smashing 1,000 blocks. | 1000 | 6 | 1 |  | /0 |
| 8 | Annihilator | smashing 100,000 blocks. | 100000 | 7 | 2 |  | /0 |
| 9 | Packrat | holding 1,000 Gems. | 1000 |  | 0 |  | /0 |
| 10 | Hoarder | holding 25,000 Gems. | 25000 | 9 | 1 |  | /0 |
| 11 | Filthy Rich | holding 500,000 Gems. | 500000 | 10 | 2 |  | /0 |
| 12 | Big Spender | spending 10,000 Gems. | 10000 |  | 0 |  | /0 |
| 13 | Ol' Moneybags | spending 100,000 Gems. | 100000 | 12 | 1 |  | /0 |
| 14 | One MEEELlion | spending 1,000,000 Gems. | 1000000 | 13 | 2 |  | /0 |
| 15 | Trashman | disposing of 5,000 items. | 5000 |  | 0 |  | /0 |
| 16 | Givin' A Hoot | disposing of 50,000 items. | 50000 | 15 | 1 |  | /0 |
| 17 | OCD | disposing of 500,000 items. | 500000 | 16 | 2 |  | /0 |
| 18 | Paint The Town Blue | using 100 consumable items. | 100 |  | 0 |  | /0 |
| 19 | Splat! | using 1,000 consumable items. | 1000 | 18 | 1 |  | /0 |
| 20 | Mad Vandal | using 25,000 consumable items. | 25000 | 19 | 2 |  | /0 |
| 21 | Embiggened | upgrading backpack size to 26 slots. | 26 |  | 0 |  | /0 |
| 22 | Space Commander | upgrading backpack size to 86 slots. | 86 | 21 | 1 |  | /0 |
| 23 | Master of Space and Time | upgrading backpack size to 196 slots. | 196 | 22 | 2 |  | /0 |
| 24 | Mine, All Mine | using a lock. | 1 |  | 0 |  | /0 |
| 25 | Let The Right One In | being added to someone else's lock. | 1 |  | 1 |  | /0 |
| 26 | This Land Is My Land | using a World Lock or Signal Jammer. | 1 |  | 2 |  | /0 |
| 27 | Ding! | reaching Player Level 10. | 10 |  | 0 |  | /0 |
| 28 | Long Time Fan | reaching Player Level 50. | 50 | 27 | 1 | 1400 Mini Growtopian | 104/1 |
| 29 | Obsessive Growtopian | reaching Player Level 99. | 99 | 28 | 2 |  | /0 |
| 30 | Supporter | supporting the makers of Growtopia! | 1 |  | 2 |  | /0 |
| 31 | Social Butterfly | being in a world with 20 other people. | 21 |  | 0 |  | /0 |
| 32 | Social Monarch | being in a world with 50 other people. | 51 | 31 | 1 |  | /0 |
| 33 | Kevin Bacon | being in a world with 99 other people. | 100 | 32 | 2 |  | /0 |
| 34 | You Like Me | having a top 1000 world for the day. | 1 |  | 0 |  | /0 |
| 35 | What A World | having a top 100 world for the day. | 1 | 34 | 1 |  | /0 |
| 36 | Best Of All Possible Worlds | having the #1 world for the day! | 1 | 35 | 2 |  | /0 |
| 37 | King Of The World | earning the World Of The Day trophy! | 1 |  | 2 |  | /0 |
| 38 | Milkin' It | collecting 100 items from providers like Cows. | 100 |  | 0 |  | /0 |
| 39 | Moo Juice | collecting 500 items from providers like Cows. | 500 | 38 | 1 |  | /0 |
| 40 | Collector Extraordinaire | collecting 10000 items from providers like Cows. | 10000 | 39 | 2 |  | /0 |
| 41 | Bubble Bubble | mixing 25 things in a Lab or Oven. | 25 |  | 0 |  | /0 |
| 42 | Mixologist | mixing 250 things in a Lab or Oven. | 250 | 41 | 1 |  | /0 |
| 43 | SCIENCE! | mixing 5000 things in a Lab or Oven. | 5000 | 42 | 2 |  | /0 |
| 44 | Superhero | defeating Dr. Destructo. | 1 |  | 2 |  | /0 |
| 45 | Bright Future | harvesting a Balance Mooncake. | 1 |  | 3 |  | /0 |
| 46 | Harvester of Worlds | using a Harvest Moon Blast. | 1 |  | 3 |  | /0 |
| 47 | Sacrifice | feeding Growganoth 50 times. | 50 |  | 3 |  | /0 |
| 48 | Costume Contest | dressing as a vampire. | 1 |  | 3 |  | /0 |
| 49 | Surgeon | successfully performing surgery. | 1 |  | 0 |  | /0 |
| 50 | Chief Of Surgery | performing 20 successful surgeries. | 20 | 49 | 1 |  | /0 |
| 51 | Surgeon General | performing 100 successful surgeries. | 100 | 50 | 2 |  | /0 |
| 52 | Spirit of Giving | giving the Growch 100 Winter Gifts. | 100 |  | 3 |  | /0 |
| 53 | Deer Hunter | shooting a player in an Antler Hat. | 1 |  | 3 |  | /0 |
| 54 | Celebrate Good Times | showing up for Growtopia's Anniversary! | 1 |  | 3 |  | /0 |
| 55 | Life of the Party | firing a Skyrocket while wearing a full Party outfit. | 1 |  | 3 |  | /0 |
| 56 | First Birthday | having a Growtopia account for a year! | 365 |  | 3 |  | /0 |
| 57 | Heartbreaker | smashing a Heartstone or Golden Booty Chest. | 1 |  | 3 |  | /0 |
| 58 | Stupid Cupid | wearing a complete Cupid outfit, including Golden Halo. | 1 |  | 3 |  | /0 |
| 59 | Four Leaves | using a Lucky Clover. | 1 |  | 3 |  | /0 |
| 60 | Little Green Man | catching a Leprechaun. | 1 |  | 3 |  | /0 |
| 61 | Sixteen Dozen | collecting 192 Magic Eggs. | 192 |  | 3 |  | /0 |
| 62 | Bouncing Baby Bunny | hatching a Pet Bunny. | 1 |  | 3 |  | /0 |
| 63 | Bash Cinco | smashing 5 Ultra Pinatas. | 5 |  | 3 |  | /0 |
| 64 | La Vida De La Fiesta | playing a Mariachi Guitar while wearing a Fiesta Sombrero. | 1 |  | 3 |  | /0 |
| 65 | The Last Celebration | detonating Super Fireworks. | 1 |  | 3 |  | /0 |
| 66 | Summer Grillin' | cooking a Cheeseburger on a Barbecue Grill. | 1 |  | 3 |  | /0 |
| 67 | Legen... | completing one step of a Legendary Quest. | 1 |  | 0 |  | /0 |
| 68 | Wait for it... | completing ten steps of a Legendary Quest. | 10 |  | 1 |  | /0 |
| 69 | DARY! | BECOMING LEGENDARY!! | 20 |  | 2 |  | /0 |
| 70 | Growtopian Of The Year | completing all holiday achievements. | 1 |  | 3 | 1868 Violet Protodrake Leash | 107/1 |
| 71 | Crack Shot | doubling the required score in Shooting Gallery. | 1 |  | 3 |  | /1 |
| 72 | Disciple of Growganoth | completing Growganoth Gulch without dying. | 1 |  | 3 |  | /1 |
| 73 | Concentrated Power of Will | completing Concentration in half the allowed time. | 1 |  | 3 |  | /1 |
| 74 | Seven Years Good Luck | completing the Mirror Maze in half the allowed time. | 1 |  | 3 |  | /1 |
| 75 | Ringu | earning a ring from the Ringmaster. | 1 |  | 3 |  | /1 |
| 76 | Wasted | wasting a Golden Ticket. | 1 |  | 3 |  | /1 |
| 77 | Sparkly Dust | finding a Comet Dust. | 1 |  | 0 |  | /1 |
| 78 | We Are All Stardust | making a Starseed. | 1 | 77 | 1 |  | /1 |
| 79 | Intergalactic | splicing a Galactic Starseed successfully. | 1 | 78 | 2 |  | /1 |
| 80 | Radiation Hunter | finding a radioactive item. | 1 |  | 0 |  | /1 |
| 81 | Growing A Third Arm | finding 200 radioactive items. | 200 | 80 | 1 |  | /1 |
| 82 | Atomic Luck | finding a radioactive item while cosmically irradiated. | 1 | 81 | 2 |  | /1 |
| 83 | Death Racer | winning Death Race 5000 against 3 opponents. | 1 |  | 3 |  | /1 |
| 84 | Second Birthday | being Level 50, and playing Growtopia for 2 whole years! | 730 | 56 | 3 | 2278 Mini-You | 115/1 |
| 85 | Crimefighter | defeating any criminal. | 1 |  | 0 |  | /1 |
| 86 | Savior of the City | defeating 100 criminals. | 100 | 85 | 1 |  | /1 |
| 87 | Hacked The Server | defeating Almighty Seth and Devil Ham. | 3 | 86 | 2 |  | /1 |
| 88 | Got Lucky Charms | defeating Paddy O'Malice. | 1 |  | 3 |  | /1 |
| 89 | A Dead Rabbit | defeating Bunny Barko and restoring order to the universe. | 1 |  | 3 |  | /1 |
| 90 | Egg Hunter | finding 20 Easter Eggs. | 20 |  | 3 |  | /1 |
| 91 | The Brutalest Bounce | winning Brutal Bounce against 5 opponents. | 1 |  | 3 |  | /1 |
| 92 | Gorro | slashing a G into somebody's shirt while dressed in a full Gorro outfit. | 1 |  | 3 |  | /1 |
| 93 | Campeon | defeating El Peligro for the championship of the world. | 1 |  | 3 |  | /1 |
| 94 | Too Many Pineapples | eating as many pineapples as you can stomach. | 3 |  | 3 |  | /1 |
| 95 | Fresh Air | defeating Pine-Fresh. | 1 |  | 3 |  | /1 |
| 96 | Fishmaster | catching a 200lb. fish. | 200 |  | 2 |  | /1 |
| 97 | Daily Challenge | ranking top 3 in a Daily Challenge. | 1 |  | 0 |  | /1 |
| 98 | Monthly Challenge | ranking top 3 in a Daily Challenge 30 times. | 30 | 97 | 1 |  | /1 |
| 99 | Failure-Challenged | getting first place in a Daily Challenge | 1 | 99 | 2 |  | /1 |

## 7. Daily bonus (C unless marked)

Functions: `DailyBonus::DailyBonus(index, name, description) @ 008ae360`, `EarnDailyBonus(client, index) @ 008c0950`,
`DailyBonusCounts @ 008af270`, `DailyBonusText @ 008b3090`, list dialog `ClientDialog::OnRequestBonusList`.
There is no login-streak reward in this build; "daily bonus" means this table.

- 13 bonuses, index 0..12 (built at 008bf2ec..008bff81). Bonus `i` has bit `1 << i` and requirement
  `5 + 5 × i`. It is available when both extra stat 0x66 and the low 7 bits of extra stat 0x86 reach the
  requirement. The dialog text names the pair "Awesomeness and Level" (I for which stat is which).
- Earned bits are stored in extra stat 0x8a and reset by the player daily maintenance (I).
- `EarnDailyBonus` returns true only the first time per day; the caller then doubles or adds its reward.
  It prints `` `8Daily <name> Complete!`` `` and plays world effect 0xc6 at the player.
- When the 11th other bonus is earned it grants index 12 itself: 2 Growtokens (item 1486). Fallbacks:
  `` `8Ultimate Bonus:`` `22 Growtokens!!`` But only room for one, sorry! `` and
  `` `8Ultimate Bonus:`` `4No room for 2 bonus Growtokens! Sorry!`` ``.
- Dialog strings: `Complete 5 Life Goals and reach Level 5 to unlock Daily Bonuses!`,
  `` add_button|bonus|`$Daily Bonuses (... ``, row `` dud_checkbox||`8<name>``: <description> `` or
  `` `2COMPLETE!`` ``, `` add_smalltext|`3Raise your Awesomeness and Level both to N for a new Daily Bonus!``|left| ``,
  `` Next bonus available at Level N! `` / `` at N% Awesomeness! ``, `Daily Bonuses will reset in ...`.

| idx | name | requirement | description string | caller |
|---|---|---|---|---|
| 0 | Gem Bonus | 5 | `Earn X Gems, for Y bonus Gems` with X = stat 0x66 × 10 gems earned today, Y = stat 0x66; console `` `8Bonus:`` `wY ... `` | `GameClient::ModGems @ 005348a0` |
| 1 | Fish Bonus | 10 | Double fish for your first catch when Fishing. | ClientFishing |
| 2 | Surgery Bonus | 15 | Double prize for your first Surgery. | ClientSurgery |
| 3 | Geiger Bonus | 20 | Double items with your first Geiger Counter use. | CrystalSystem |
| 4 | Super Bonus | 25 | Double prize for your first Villain defeated. | ClientSuperhero |
| 5 | Token Bonus | 30 | Get 1,000xp with your first Growtoken. (`` `8Bonus:`` 1,000 XP! ``) | GameClient |
| 6 | Lobster Bonus | 35 | Double items in your first Lobster Trap. | ClientFishing |
| 7 | Wolf Bonus | 40 | Double prize for your first Wolfworld. | not located |
| 8 | Pet Bonus | 45 | Bonus Pet Trainer Medal for your first Pet Battle. | PetBattle |
| 9 | Synth Bonus | 50 | Double prize for your first Chemsynth. | Chemsynth |
| 10 | Cooking Bonus | 55 | Get a Mac n' Cheese Star for your first edible meal Cooked. | not located |
| 11 | Life Bonus | 60 | Get a Growtoken for finishing all 3 Life Goals. | Telephone |
| 12 | Mega Bonus | 65 | Get 2 Growtokens for earning all other Daily Bonuses! | `EarnDailyBonus` itself |

## 8. `ClientSuperhero` (brief)

Turn-based card battle against supervillains, 33 methods at 007a4800..007be900: `InitBattle @ 007b1f80`,
`GenerateCardSelect`, `SelectCards`, `UseCard @ 007ad5c0`, `ApplyBuff @ 007bc720`, `TakeDamage`,
`ProcessNextTurn @ 007be900`, `AwardPrizes @ 007b0180`, plus card-choice AI and dialog renderers. It feeds
daily bonus 4, the CRIMINAL goal and achievements 85-87. Not needed for core parity and not audited further.

## 9. Comparison with our server (`server/src/`)

Read for this comparison: `session.hpp`, `gameplay.hpp`, `items.hpp`, `character_state.hpp`, `commands.hpp`
(searched, not read in full: `modern_special.hpp`, `player_store.hpp`).

| feature | reference | our server | gap |
|---|---|---|---|
| Character state update (type 20) | neutral values speed 250, gravity 1000, accel 1200, knockback 200, water 125, range bytes 0x80 + add, flags, punch fx | **implemented** with the same neutral values (`character_state.hpp`) | values never derive from equipment |
| Clothing → playmod | fixed table, 385 items → mods (1.5) | **missing**: equip only toggles `Session::clothing` | table lookup on equip/unequip, recompute and broadcast state |
| Double jump from wings | mod 5, historical flag 0x2 | **partial**: flag only via `/doublejump` | grant from the item table |
| Speed, high jump, swim items | summed deltas with clamps (1.3) | **missing** | sum deltas per equipped item |
| Punch damage | `6 + add`, HP ×6, heal timer | **partial**: `fist_damage = 6`, durability cap and reset timer present; no modifiers | add per-item modifier, floor 0 |
| Punch / build range | `2 + add` tiles, add ≤ 2 | **partial**: state bytes fixed at 128 | per-item add in state and in the reach check |
| Knockback, punch fx, skin, cosmetic flags | per mod | **missing** | from table; 5.63 ids and bits need confirmation |
| Mod console lines and sounds | `(mod added)` / `(mod removed)` | **missing** | strings in 1.4 |
| Mod slots, timers, eviction | 12 slots, expiry tick | **missing** | needed for timed mods |
| Consumables | 248 defs, 15 types, jammer, XP | **missing** | 3.2 and 3.3; start with types 2, 3, 4, 1 |
| Item effects / artifacts | `item_effect` data | **missing** | 2.3 |
| Item metadata | text file | **implemented differently** from v27 `items.dat` | none; key the playmod map by id and check names against v27 |
| Store pages and catalogue | 7 pages, 139 items | **partial**: fixture tabs, one item (`door_pack`, 15 gems, 1 Door + 1 Sign, same as reference) | catalogue 5.4 and page texts |
| Purchase validation and receipts | gems or tokens, slot checks, fixed messages | **partial**: gem and room check for one pack, own wording | reference messages, random payloads, token currency |
| Backpack upgrade | formula 5.3 | **missing** | formula 5.3 |
| Gems | persistent balance, earned in play | **partial**: `mock_gems = 25` per session, `OnSetBux` | persistence and earning |
| Growtokens | item 1486 as store currency and bonus reward | **missing** | 5.4 token page, section 7 |
| Achievements | 100 defs, 17 event families, +100 XP | **missing** | section 6 |
| Daily bonus | 13 bonuses | **missing** | section 7; needs level and awesomeness |
| Life goals | `goal_definitions.txt` | **missing** | 4.3; loader not audited |
| Config limits | per-world cap 65, rate limits, broadcast cost | **not found** in the files read | optional |
| Real-money IAP, Tapjoy | present | out of scope | none |

## 10. Open points

- Flag bits, punch fx ids and state-packet tail from this build are historical-server evidence. Confirm each
  against the 5.63 dump before sending non-neutral values to a 5.63 client.
- Item ids and names must be checked against the v27 `items.dat`; this build ends in the 54xx id range.
- `GameWorld::OnUseConsumableItem` did not decompile; type-0 item behaviour is known from strings only.
- Unresolved: `ConsumableDef.a` bits, store payload types 3-9, achievement ints at +0x20/+0x24,
  `Battle::BlockDamageModifier` outside battles, `add_clothes` column 11, the goal loader, which of extra
  stats 0x66 / 0x86 is level or awesomeness, `effect_flag` bit mapping.
- Nothing here was run: static decompilation, disassembly replay and data-file reading only.
