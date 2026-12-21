# Old-server behaviour to confirm with 5.63

These features follow the historical server export. Each line says what was implemented, the old function address and what to check in the 5.63 client. "Static" means a 5.63 code read exists but no live run was made.

## Quests, consumables, ovens, steam and challenge tiles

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
