# To confirm with the 5.63 client

The C++ server follows the old server's code. This file lists what still has to be checked
against the modern 5.63 client. Features are built from the old server first and confirmed
here later; a line is removed once a running 5.63 client has confirmed it.

Each line gives what was implemented, the old server function (address in the reference
export) and what to check. "Guess" marks anything the old code did not show. Gaps in the Rust
client go in [rust-client-gaps.md](../rust-client-gaps.md) instead.

None of the features below has been played with a real 5.63 client.

## Read from old code only

- **Particle effects** (paint, blasts, laboratory, crystals, sewing): game update 17 with the
  effect id, as the old server sent it. Check the field that holds the id and the ids
  themselves, such as 0xa8 paint, 0x30 stars, 0x2c lab, 0x61 crystal.
- **Hair colour** (hair dye, shampoo): colour at offset 44 of the character-state packet.
  `OnUseConsumableItem` @005bf910. Check the offset and channel order.
- **Paint buckets:** tile colour bits, `OnUseConsumableItem` @005bf910. Check the bits per colour.
- **Weather machines:** weather ids from the old item data, `HandleTileChangeRequest` @005afa70.
  Check the ids and `OnSetCurrentWeather`.
- **Giving Tree:** growth time 14,400 s comes from the old item data, because the 5.63
  catalog has 0. Check the time shown.
- **Pet battle pets, Sales-Man, Secrets, artifacts, sewing, crystal and laboratory tables:** old
  item ids. Names were checked against the 5.63 catalog where the code lists them; prices and
  recipes were not.
- **Dialogs** (all side systems and tile families): text and button names come from the old
  server. Check that 5.63 draws them and returns the same field names.
- **Life Goals and Telephone pages:** `Telephone::MakeTelephonePage` @006fb480. Check
  `text_scaling_string`, `add_button_with_icon` and `END_LIST`.

## Read from the 5.63 client's code, not yet tried with it running

- **World moves started by the server** (curse, cross-world `/pull`, world blasts):
  [server-world-move.md](server-world-move.md).
- **Game Generator:** team join packet 0x1b (`Battle::BroadcastPlayerJoin` @005d1740) and battle
  events 0x1c (`BroadcastEvent` @005d1910, `SendBattleState` @005d1970). The 5.63 handler for
  0x1b was not read field by field, so it is the least certain.
- **Pet battles:** packet 0x21, `GameWorld::SendPetBattlePacket` @0058b440.
- **Adventure items:** packet 35, `GameWorld::SendSpecialPacketToOneGuy` @0058b340.
- **Carnival:** `OnCountdownStart`/`OnCountdownEnd`, `GameClient::CountdownEvent` @00530120, and
  score as packet 0x1c event 7.

## Tile data taken from the Rust client's parser

`client/src/modern_extra.rs` supplied these layouts. Check each with the real client.

- **Silkworm:** kind 31, `TileExtra::Serialize` @00797a60. The seed colour field is a guess.
- **Chemsynth tank:** kind 53, `Chemsynth::OnWrench` @00631ca0; tile flag 0x40 marks
  highlighted tanks.
- **Tile families:** camera 7, Giving Tree 28 and 29, Steam Organ 30, Steam Engine 38, weather 40
  and 49, VIP Entrance 44, Fossil Prep Station 50, storage box 54, oven 55.
  `TileExtra::Init` @007957d0.

## Not sent yet

- **Fishing:** no line or bobber animation. `ClientFishing::StartFishing` @007c39e0.
- **Item throws** from Sales-Man, Chemsynth and pet battle prizes: they go straight to the backpack;
  `ThrowItemAtPlayerFromPosition` is not sent.
- **Noclip:** no character-state bit is sent (`moderation.hpp`).
- **NPCs:** none exist yet.

## Quests, consumables, ovens, steam and challenge tiles

"Static" means the 5.63 code was read but not tried with it running.

- **Thrown items** (ThrowItem functions @005871e0, @00587300, @00587430): update 19 kinds 3, 4 and 5 for consumables, cooking, Nuclear Fuel, daily turn-in and challenge prizes. Static; check the delay at byte 0x14 and the flight in the client.
- **Snack effects** (SendNPCPacket @0058b9b0): update 34 with type 5. Static; check that burp, pow, popcorn and puke draw.
- **Particle ids** (OnUseConsumableItem @005bf910): update 17 with the old ids for fireworks, fire, gifts and bonuses. The id field is confirmed statically; check that each id still draws the same effect.
- **Fireworks and rockets** (@005eeb30, @005f0ff0, @005ef2e0): check prize item ids and particles.
- **Summer Surprise spawning** (TryToSpawnSummerSurprise @005ef040): check item 836 and its tile change.
- **Door Mover and World Lock mover** (MoveDoor @006d96b0, MoveLock @006d99c0): the door mover makes everyone re-enter (@005adec0). Check both tile updates and the re-entry callback.
- **Block Glue, fire and water items** (IgniteTile @0058ac90): check the tile flags in the full tile update.
- **Megaphone** (@0067dc80, HandleMegaphone @00669e80, DoBroadcast @00537840): check the dialog and the broadcast text.
- **Growch gifts and heart** (GrowchGifted @005f61b0, GrowchTouchedHeart @005f0890): check item ids 3210 and 3212, the weather ids and `action|play_music`.
- **Lumber Axe and Giving Tree** (HandleTileChangeRequest @005afa70): check tile extras 28 and 29 after a chop.
- **Balance worlds** (WorldBalancer @00903810, OnJoinRequest @0053c860): check whether 5.63 still uses numbered copies of these worlds.
- **Weather machine ids**: 28 newer machines take their id from the catalog effect field, not from the old server. Check the shown weather, for example 5654 (id 36) and 16406 (id 88).
- **Daily Quest** (DailyQuestInfo @008e5060, HandleCallClick @006f5360): check the phone page dialog, and whether live 5.63 still uses these item requests and rewards.
- **Epic Quests** (InitCrazyJim @00705670, GenerateEpicQuestPage @006eb6b0): check the quest list, the page layout and `interface/large/epic.rttex`.
- **Biweekly Soul Quests** (CreateWeeklyGoals @00704420, GenerateWeeklyGoalsPage @006edaf0): check the page, the goals and the Soul Stone (5202).
- **Ovens** (OnRequestOven @006b9fb0, PunchedActiveOven @00639a70): tile extra 55 and its heat values are confirmed statically. Check the dialogs, cooking times, recipes and scores.
- **Steam machines** (SteamManager::Update @00909a90, SendSteamPacket @0058b0f0): update 32 is confirmed statically. Check puff timing and each subtype.
- **Spirit Storage Unit** (HandleSpiritStorage @006ddeb0, SpiritStoragePrize @005f2320): tile extra 41 with one u32 is the old layout and matches the 5.63 length. Check the ghost percentage, steam subtypes 0x14 to 0x16, and that 0x16 changes the tile to 3726.
- **Challenge Timer and Flags** (StartChallengeTimer @00533370, ChallengeTimerWin @00539030, HandleChallengeTimerDialog @006a95c0): extras 45 and 33 have no network payload (static). Check the timer callback, dialog and flag dialogs.
- **Clothing item effects** (GetActiveEffects @004c4e80): speed, punch effect, range and knockback of 5088, 5206, 5264, 5276 and 5424, and double jump of 5020 and 5322. Check the values and the punch effect ids.
- **Ancestral artifact slot** (ToggleArtifact @00538900, BroadcastClothing @00538310): activation of type 107 toggles it, and the last vector of `OnSetClothing` is (artifact, sound, 0). Check the activation packet and that vector.
- **Artifact level 6** (5134, 5152, 5170, 5188): newer than the old server, so it equips without an effect. The 5.63 bonus is unknown.
- **Artifact resonance** (CheckForResonanceWithArtifact @00776470): check the clothing pairs and texts.
- **XP bonuses** (GainXP @0054ca60): Totem of Wisdom and Food: Extra XP, effect 0x31. Check the effect.
- **Block bonus** (OnItemKilledSpawnItemsOnTile @0059d2b0): update 36 with effect 0x17. The old server writes the id to header byte 3 and 5.63 reads the net id field (static), so both are set. Check the effect.
- **Gem bonuses** (@0059d2b0): Lens of Riches, Food: Breaking Gems and Gem Bonus, effects 0x1c and 0x1d. Check the effects and amounts.
- **Growth bonuses** (ApplyClientItemEffectGrowMods @00586c10, planting @005a5400): Seed of Life and Food: Tree Growth. Check that the full tile update shows the shorter growth time.

## Legendary quests and seasonal holidays

- **Legendary Quests** (InitQuests @008bcdf0, HandleWizardDialog @008b7450, TurnInQuestStep @008af330): wrench on Legendary Wizard 1790. Check the dialogs `wizard_quests`, `wizard_begin`, `wizard_turnin` and `wizard_quit`, the step items and whether the shown step starts at 1.
- **Great Legendary Orb** (HandleTileActivateRequest @00598450, DidFuriousForRiddle @0059a1d0): activation of 1792 gives 1794, `/furious` next to it is the Ouroboros riddle. Check the ids.
- **Wizard tree** (OnPunchedTreeWithFruit @005a83b0): harvesting 1791 leaves the wizard tile. Check the tile update.
- **Legendary Title** (GetClientFormattedName @00517b80): the name gets " of Legend" in the spawn text and `OnNameChanged`. Check how 5.63 marks the title.
- **Ring Quest** (OnRequestRingmasterDialog @008bb920, InitRingStep @008aedc0, CompleteRingQuest @008c11f0): Ringmaster 1900, ten Golden Tickets, dialogs `ring_quests`, `ring_begin`, `ring_turnin` and `ring_quit`. Check the ring list and dialogs.
- **Goals list** (OnRequestGoalsList @006b0f20): quest sections above and below the Life Goals. Check the page.
- Holiday selection and greetings (0073bbd0, 0073bf30): names, effect rates and login lines of holidays 1-12. Check the holiday numbers 5.63 sends in the logon settings (`active_holiday`, 00527f20, not sent here) and the greeting texts.
- Bunny Egg 610 and Magic Egg 611 (005a5400, 005ecff0): grown one egg at a time, broken by size. Check tile extra 15 (u32 count), effects 0x42/0x43 and the prize ids.
- Egg-Hunting Basket 2558/2560 (007eb540, 007eed40, 005ed410): hidden egg, beeps and the charge time. Check effect 0x72 and its strength value, and whether 1,800 charge steps are seconds.
- Heartstone 392 and Golden Booty Chest 3402 (005ebf10): weighted contents. Check the item ids.
- Lucky Pinata Hat 1568 (005ede80): hat prize for everyone within 320 px of a smashed Ultra Pinata. Check that 5.63 still turns it into 2594.
- Blarney Stone 1508 (005f1310), one per world and day, Emerald Shard 2410 hourly (005f1c70): check the texts and what activates the stone; the maps are stand-ins.
- Hand Scythe 1068, fuel packs, Harvest Festival and Anniversary harvests (005a83b0, 005ef670): check effects 0x2c, 0x31, 0x32 and 0x6a.
- Growganoth (005f3aa0, 005efbe0, 005faeb0): swaps, rewards and the drop zone at x 1600, y 480. Check weather 9 and flag 0x40 on Evil Eye 1226; the map is a stand-in.
- Stuff-4-Toys Box 4264 (005f7580, 006a74d0): dialog `stuff4toys` and the three donor gifts. Check the dialog fields.
- Pineapple Festival (005f9ee0, 005f8c40, 005a5400): belly levels, thrower's magic, prizes, pineapple splices. Check playmods 109-115 and 186-189 and effect 0x88.
- Winterfest Calendar 5318 (00587b80): one drop per day of December, then 5320. Check that the opened day is the u32 of tile extra 9.
- Valhowla (008acd70, 0053c860): challenge item 4364, worlds VALHOWLA_1-100, four treasures, Epic Quest 18. Check tile action 94, flag 0x40 for one player and OnCountdownStart; the map is a stand-in.
- Super Duper Broadcast (0051b1d0, 0063fa70, 004f4830): dialog `superduperbc`, then `OnSDBroadcast` with "name, world, three lines", an empty string and the world number. Check the call's values and the `sdbrespond` reply with `worldname`.
- Achievement list and Achievement Block 982 (0061f4d0, 006224f0): dialogs `alist` and `achieve_reply`; the tile data is under "Tiles and machines". Check `add_achieve`, `add_achieve_button` and whether 5.63 still opens a server dialog for the list.
- World Rankings (006133c0, 006211a0, 006afd70): dialogs `ranking` and `toprated`, Scoreboard 948. Check that 5.63 still uses them.
- Got punched (005a7220): game packet 0x17 from the player who was hit, puncher's net id at offset 8. Check that 5.63 still sends it (Deathmatch, Gorro outfit, Antler Hat, Cloak of Falling Waters).
- Profile 980 and Newspaper 5016 (0058c8f0, 005667d0): dialogs `profile` and `gazette`. Check that 5.63 sends packet 10 for the Profile.
- Daily maintenance (0052b250): Epic Quest 8 and the moderators' bonus. Nothing to check in the client except the texts.

## Tiles and machines

- **Mannequin** (@00643830, @0063ec10, HandleMannequinEdit @0064f640): extra 14. Check the clothing shown, the dialog, and the two look words for action 49, which are sent as zeros.
- **Dressup Table** (@00642d90, HandleDressupRequest @00641100, @0064afd0): check the tile data, the outfit swap and the dialog.
- **Ticket Booth** (@0064c7e0, HandleTicketBooth @006444c0): check item ids, the 100 rarity price and the dialog.
- **Toy Box:** nothing implemented; no item in the 5.63 catalog has action 48.
- **Achievement Block** (@006224f0, HandleAchieveReply @00612250): extra 10. Check the etched achievement id and the last byte.
- **Portraits and Art Canvas** (@0069aab0, @006abd90, @00675150, HandleArtCanvas @00684b40): extra 48. Check expressions, paint cost, and the two look words for action 88, which are sent as zeros.
- **Fish Tank and Fish Mount** (@0066de00, @0066a510, @00699ed0, @006a8c70): check the fish list words, the tank flags and the size limits.
- **Solar Collector** (@0066ee90, @00666340, FindNextFullSolar @00741d40): check the charge clock.
- **Spotlight** (@0066b8a0, HandleSpotlight @00665450): check the character flag and how long it lasts.
- **Super Music** (OnRequestSuperMusic @006bdeb0, HandleSuperMusic @006c1370): check the note text format and volume.
- **Xenonite Crystal** (@006497a0, HandleXenoniteEdit @006403b0, XenoniteToggle @0058a8a0): check the switch bits in the tile data and the movement values after a toggle.
- **Bunny Egg** (BreakBunnyEgg @005ecff0): extra 15. Check the egg counter and the prize ids.
- **Jammer world tags** (AddClient @005a9f00): check the words after the world name.
- **Clothing Compactor** (@0067d150, HandleCompactor @0068b1e0): check the dialog. Gems use the rarity rule only; the old per-item override values are not in the export.
- **Food Grinder** (@006bbfe0, HandleFoodGrinder @006bb010): check the 18 food ids and particle 0xdd with the item id as parameter.
- **DNA Extractor and Processor** (@0069b6a0, @006967a0, @006a5a00, @006a68b0, DNACombo @00696580): check `add_item_picker` replies, extra 51 without data, and the product ids.
- **Howler and Trickster** (OnRequestBlaster @006a1b40, @00697d80): extra 52 without data. Check the dialog; no projectiles are sent.
- **Autoclave** (@006b6b40, HandleAutoclave @006b84d0): check the 13 tool ids and effect 0xa2.
- **Geiger Charger** (@006b9ac0, @006b9d30): extra 57 with one u32 of seconds and tile flag 0x40. Check the charging picture and the 3600 seconds.
- **Steam Organ** (@00671d30, HandleOrgan @00669af0): extra 30 as u8 instrument and u32 note. Check the sound and the note order.
- **Forge and Anvil** (OnUseConsumableItem @005bf910, GetForgeString @007918a0): extra 27 with one u32 of degrees. Check the label, the cooling rate and effect 0x2c. Guess: when too few parts are held, that refusal comes before the tool checks.
- **Balloon-O-Matic** (@0064dcf0): only the refusal outside Balloon Warz.
- **Battle Pet Cage** (@006789f0, HandleBattlePetCage @00685730): extra 36 as name and three u32 pet ids. Check the order of the ids and the item pickers.
- **Prize blocks** (SpawnObjectFromDestroyedTile @0059d7e0, LockesMysteryBox @008d05c0, TreasureHoard @005f2210): check the prize ids.
- **Provider rules** (OnPunchedProviderWithFruit @0059c9b0): check prize ids for the Unicorn, Science Station, bait, Wool with shears, and the ATM effect 0x1d.
- **Crystals** (SetupTileExtra @0079c930): extra 20 with the code string, from our parser for item type 56. Check the digits' order and colours.
- **Hidden splices and starseeds** (@005a5400) and the **Crystal Gate secret** (HandleTileActivateRequest @00598900): check the item ids.
- **Epoch Machine and Infinity weather cycles:** not implemented; the old export has no code for item 5958 or for any cycle.
