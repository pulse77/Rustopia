# Pickaxe and item-effect investigation

Static Ghidra research, 2026-10-10. Authority: `/WindowsGame/gameFiles/Growtopia v2-994/Growtopia.exe` in existing `GrowtopiaReversal-v2.994`. Android supporting map: `/com.rtsoft.growtopia_2.994.apk/lib/arm64-v8a/libgrowtopia.so`. No original-game process, debugger or live memory was used. No gameplay changes were made.

## Confirmed client boundary

The Windows text item-definition loader `FUN_140276360` recognizes `item_effect`, `effect_flag`, `effect_toggle_flag`, `effect_toggle_mod`, and `effect_flagMay2019` but ignores their bodies. These branches only avoid the unknown-directive warning. They do not read an effect enum, assign a flag, or adjust punch damage. See retained [Windows decompilation](pickaxe-windows-text-item-loader.json). `item_effect` string at `140366880` has a reference at `140277e63` in that function, retained in [xref result](pickaxe-windows-item-effect-xrefs.json).

Android named `ItemInfoManager::Load(TextScanner*)` at `0091a720` corroborates the same ignored directives, separately from its implemented visual `set_fx_flags` parser. See [Android loader](pickaxe-android-item-load.json). This is direct evidence that server-style item-effect directives exist in shared loading vocabulary but are not implemented by the client loader. It does not recover the authoritative server definitions or identify an Enhanced Digging enum value.

Android `ItemInfoManager::ActivatePlaymod(int,ePlayModType)` at `0091a6dc` writes its third argument to `ItemInfo+d0` with Android stride `198`. The function's retrieved incoming references are export, GOT-indirection, and data references, with no executable direct caller in that result. See [function](pickaxe-android-activate-playmod.json) and [references](pickaxe-android-playmod-xrefs.json). This API name alone cannot establish that Pickaxe invokes it, or that Windows uses the same layout. No Android layout has been transferred to reconstruction code.

Android named `NetAvatar::SetCharacterState(GameUpdatePacket*)` at `00a9d4a0` directly takes character flags and movement/timing parameters from the packet; [retained decompilation](pickaxe-android-setstate.json). This gives context for server-sent avatar state but does not identify a specific digging bit.

## Bounded negative evidence and unresolved questions

Defined-string searches in both Windows and Android found no `Pickaxe` or `Enhanced Digging` effect text (Android only unrelated `enhancedSearchGuide`). A full Windows instruction search for operands containing `0x40000`, retained in [instruction result](pickaxe-windows-40000-instructions.json), did not identify an item durability/effect consumer: exact masks are in unrelated engine code, renderer state, or avatar gravity paths. Modern item-record `v9` first word `0x40000` is shared by many ordinary clothes according to the database investigation and is not established as the digging effect.

The ordinary network punch path investigated by the parent sends the selected fist item/request; damage is received from the server. Together with the explicitly ignored effect directives this puts the unresolved equipment-to-damage policy at the server authority boundary. The supplied private server lacks that policy. We have **not** recovered an Enhanced Digging enum/status bit, the set of items that grant it, nor the exact real-server damage increment.

The supplied screenshots' hit counts are compatible with raw durability divided by 6 for fists and rounded-up division by 8 for enhanced punches: Dirt18 ->3/3, Rock60 ->10/8, Crystal90 ->15/12. They are also compatible with some fractional policies. They do not uniquely prove any multiplier, rounding behavior, or version2.994 server rule. Earlier proposed fist5/pickaxe6 arithmetic was unverified and does not fit these screenshots.

Saved Windows Ghidra tag `BreakingResearch_TextEffectDirectivesIgnored` on `140276360` with a provenance comment; program save succeeded. Remaining work requires a compatible official server observation/capture or authoritative server effect definitions to establish the real calculation. Running the client against the existing one-hit fixture cannot by itself recover that policy.
