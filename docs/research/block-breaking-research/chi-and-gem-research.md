# Chi and gem-drop metadata: Windows 2.994 static findings

2026-10-10. Ghidra identified the open authoritative Windows program as
`/WindowsGame/gameFiles/Growtopia v2-994/Growtopia.exe`, explicitly targeted as
`Growtopia.exe` in every Windows call. Android2.994 arm64 `libgrowtopia.so`
provided named discovery routines; Windows counterparts were independently
checked. Raw pseudocode is retained beside this report.

## Gem amounts are computed from rarity and flags

Android `OnBlockSmashSpawnThings`00938650 matches Windows140271be8 through
the output initialization, Random3/4 drop branches, rarity999 exclusion,
Random20 one-gem bonus, rarity thresholds and conditional fivefold multiplier.
Windows rarity is the u16 at `ItemInfo+0xe0`; exclusion flags are primary flags
at+0x72 bit2 and the first v9 word+0x74 bit17. These are recovered Windows
offsets, not transferred Android layout assumptions.

For the ordinary branch, after choosing block/seed drops (which can return
before gems), eligible items get:

- A one-gem bonus when `Random(20)==0`.
- If rarity>=8: add `Random(n)`, where `n=floor(rarity/4)` for rarity>=31,
  otherwise `n=floor(floor(rarity/4)*3/4)`.
- A nonzero boolean second argument forces the initial one gem and multiplies
  the final gem count by5. Its full call-site semantic is not established here.

Windows `Random`14008c41c returns the CRT random result modulo its integer
argument, or0 for argument0; Android named `Random(int)`00857020 confirms
exclusive upper bound. Therefore the **ordinary helper's** possible amounts
for the modern records supplied by the user are:

| Item | Modern rarity | Base helper gem range |
| --- | ---: | --- |
| Dirt | 1 | 0..1 |
| Rock | 1 | 0..1 |
| Crystal Block | 100 | 0..25 |

Crystal computes `Random(25)` (0..24) plus the possible1 bonus. The supplied wiki
screenshot says0..26; that exact maximum is **not reproduced by this2.994
Windows helper**. It must remain a version/server/wiki difference or an
unresolved additional modifier, not be invented as a26 field in items.dat.
Networked production gameplay remains server-authoritative; finding a client
helper does not prove every server's gem logic calls it.

Android `GemsToSpawnOnTreeSmash`009384cc matches Windows140271a54. It has
a different minimum bound of2 and lacks the ordinary block's one-gem bonus.
Do not conflate block and tree drop functions.

## Chi is a distinct element field

Android `StringToItemElement`009170a4 led to the Windows `EARTH` string at
140365ec0, whose cross-reference identifies14027f4c4. Both routines implement:

| Text | Element |
| --- | ---: |
| EARTH | 0 |
| FIRE | 1 |
| AIR or WIND | 2 |
| WATER | 3 |
| NONE | 4 |

Windows140276360 calls that converter on a text-item-definition field and stores
the result into `ItemInfo+0x0c` (`puVar18[3]`). Windows14027b344 independently
groups item rarities by that same+0x0c field and prints the distinctive
`TOTAL: F%d E%d W%d A%d...` report; Android named
`ItemInfoManager::ShowElementRarities`0091cf1c has the same structure.

The retained Windows record serializer1402753f4 writes+0x0c in its **offline
branch**; the network branch omits it. The existing modern main-items reader
does not map an interpreted element field from its schema. Thus an authentic
offline element value and its omission from the wire/common modern schema
are established. A direct modern suffix-to-chi mapping is not established.

The common `material` byte is a separate native field+0x08. Modern Dirt0,
Rock2,Crystal1 material values cannot be substituted for chi: the screenshots
label both Dirt and Rock Earth and Crystal Wind. The user-provided screenshots
support those classifications; exact values read from native item objects
were not observed in a live client during this investigation.

## Evidence and limits

Retained Windows files: `windows-140271be8.c`, `windows-140271a54.c`,
`windows-14008c41c.c`, `windows-14027f4c4.c`, `windows-140276360.c`,
`windows-14027b344.c`. Android files: `android-00938650.c`,
`android-009170a4.c`, `android-0091cf1c.c`, `android-00857020.c`,
`android-008530cc.c`. Serializer evidence remains in
`docs/evidence/items/windows-1402753f4.c`.

This is static native analysis and read-only database decoding. No original
client/server launch, live-memory observation, or gameplay changes occurred
in this subtask. Caller semantics, live2.994 element values, and exact current
wiki Crystal0..26 behavior remain unresolved.
