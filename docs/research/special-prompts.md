# Stand-over captions

## Scope and evidence

The 2026-12-15 investigation queried the Ghidra bridge for GrowtopiaReversal-v2.994, explicitly selecting Android ARM64 libgrowtopia.so. The [retained helpers](../evidence/special-prompts/) are named by Ghidra address. [Android dispatch](../evidence/tile-prompts/00a90964.c) and the [Windows 2.994 counterpart](../evidence/tile-prompts/140248b8c.c) agree on the item IDs and action checks. The [Windows serializer](../evidence/door-collision-research/static/14029404c.c) and Android 00942f30 inform field order. The current wire boundaries still come from modern_extra.rs. The current offline v27 catalog source and hash are in [world features](world-features.md). The code reads session metadata, including the reused 14400-second Giving Tree field.

## Branch audit

The avatar center selects a tile. Underfoot dispatches to a specialized caption, explicitly suppresses empty states or falls back to the existing sign, door, provider, vending, heart and generic record logic. The tree and root lines share one rectangle. Permissions use the client's current lock model. Timestamps are session-relative and reset on a complete tile replacement. Projection never writes to the received body.

| Android routine | Data used | Behavior |
| --- | --- | --- |
| 0093cdcc, 0093d53c | Tree, soil one row below | Growth and access-aware harvest, active levels and mature roots. The ARM64 branch at 0093d688 checks bit 6 before bits 5 and 9. See root-asm.json and prompt-strings.txt, the string pool beginning at 0111e1c0. |
| 00927a74, 00927af0, 00927b5c, 00927bc8 | Fertile soil and 16 six-ID families | Distinguish a developing root, short roots and mature roots. |
| 0093dce4 | Giving Tree 3200, extra 28 | Hide in weather 12/13 or when flagged, show decoration and time or gift action. |
| 0093efa0, 009466d0, 00946714, 00946758 | Silkworm 3316, extra 31 | Name, food, water, sickness, production, age and cause of death. |
| 009412c0 | Action 98, extra 55 | Heat and ingredient pairs, signed item cooking time and cooking status. Skip idle ovens and excluded IDs. |
| 00940b7c, 00b330fc | Action 87, extra 47 | Custom title, mounted item, grade and weight for fish. |
| 0093f6b0 | Sewing Machine 3354, extra 32 | First material, seven stitch types and second material. |
| 00940790 | Spirit Storage 3724 | Five percent per unit, danger above 100 percent. |
| 0093e4a8, 0093e808 | Forge 3194 and Steam Engine 3558 | Degrees, decreasing toward zero. |
| 0093cd6c, 0093fb80 | Extra 26 | Solar mode bits and 86400-second charge. |
| 0094589c | FinalizeGrowth | Aging, silkworm counters, cooling extras 27 and 38, oven progress at the heat rate. |

The original dispatcher tests item 4858 after provider handling. The client uses the non-provider case and Balloon Warz weather as a provisional event signal. The native avatar event byte is not independently identified on 5.62. Billboard text from another avatar is a separate path, outside tile metadata. The native client setting bit for hiding fish captions, special door label substitutions, access exceptions, newer root families, exact timer formatting and the native prompt lifetime are unresolved. No live 5.62 state was changed or inspected in this pass. The modern replacement tests use synthetic records and the same parsing path used for network updates. They verify interpretation within this client, not live equivalence.
