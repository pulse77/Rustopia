# Character parameters and extra movement grants

The Windows private server sends a targeted game update 20 after appearance
updates, including spawn and equipment refresh. It follows with update 45
when the actor has nonzero extra movement flags. Both use the same ordered
channel. This ordering matters because receiving 20 clears the avatar's jump
charge and extra modifiers.

## Evidence

* The [5.63 protocol audit](../docs/research/5.63-audit/protocol.md#packet-20-in-detail-0x140521790-decompiled)
  records dispatch at 0x1405658f2, the state setter at 0x140521790 and the
  extra-mod setter at 0x140521750. The packet target is net ID at update
  offset 4. Reach bytes 2 and 3 are biased by 128. The primary state is at
  0x14 and the secondary state at 0x0c. The swimming limit, acceleration,
  knockback, speed limit and gravity use floats at 0x10, 0x18, 0x1c, 0x20
  and 0x24 respectively. Add four for offsets within the complete message.
* I checked the private Windows 5.43 PDB export
  `code/game/Net/NetAvatar.c`, constructor lines 637–639 and 704–721,
  `SetCharacterState` 0x140b8b6c0 lines 18007–18061, and
  `SetCharacterExtraMods` 0x140b8b680 lines 17974–17984.
  This provides names for the fields. The normal punch type and default
  hair, eye and pupil colors follow the 5.43 constructor. Their exact
  defaults remain unverified in 5.63.
* The [5.59 live packet summary](../docs/archive/5.59/5.59-packets/20261014T225447848Z-pid24316/worlds-and-other-actions.md)
  records neutral reaches 128/128 and floats 125, 1200, 200, 250 and 1000
  in updates 79 and 849. These are the private baseline. The 5.63 static
  findings establish the field layout and reset behavior. They do not
  establish that all 5.63 servers send identical values or cadence.

## Loopback checks

Use `/doublejump 1` and `/doublejump 0` for the primary double-jump flag
(5.43 `types.h` CHAR_FLAG_DOUBLE_JUMP = 2). Use `/jumpflags 0..7` for the
first extra-mod byte. Bit 0 enables [charged jumps](../docs/research/jump-5.63.md),
and bit 2 enables the [drop jump](../docs/research/5.63-audit/gameplay.md).
Bit 1 is identified as double-tap dash in 5.43 only. Its behavior on 5.63
remains unresolved. These commands are local test controls and last until
disconnect. No ability is inferred from a clothing slot. Equipment-specific
grants require separate evidence for each item or modifier family.

`character_state_test.hpp` checks actor targeting, the five neutral floats,
reach, packet shape, sequencing and clearing. The comparison is static plus
private server tests. No native client was run in this pass.
