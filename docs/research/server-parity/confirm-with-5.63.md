# To confirm with 5.63

Behaviour implemented from the old server export (`references/server-binaries`) whose 5.63
format or behaviour has not been checked. One line per feature: what was implemented, the old
function address, and what to check in 5.63. Remove a line once it is confirmed.

## NPCs, Wolfworld, Geiger, villains and events

Already confirmed in 5.63, listed here only as a reference: the headers of game packets 17
(particle), 19 (item effect), 31 (fishing line) and 34 (NPC), and tile extras 21 and 57
(`docs/research/5.63-audit/protocol.md`).

- Geiger ping: packet 17, effect 0x72, strength at +0x20 and Geiger Day direction at +0x28 (`PlayMod::OnUpdateGeiger` 007eb540). Check that effect 0x72 is still the Geiger ping and reads both floats this way.
- Item throws: packet 19 modes 3, 4 and 5 (`GameWorld::ThrowItemAt...` 005871e0, 00587300, 00587430). Check the meaning of each mode in the handler.
- Geiger Charger 4654: flag 0x40 while in use, extra 57 counting up to 3600 (006b9ac0, 006b9d30). Check the flag and the full value.
- H.R. Geiger crime tile 2302: extra 21 as name, timer, villain 0x12 (`OnFindRadioactive` 0079e460). Check the field order and the villain number.
- Wolfworld countdown and totem: `OnCountdownStart`/`OnCountdownEnd`, effect 0x2e, tile 2994 activation by packet 7 (`TouchedWolfTotem` 008ac670). Check that 5.63 activates 2994 (item action 17) and still has effect 0x2e.
- Valhowla Treasure 4368: activation by packet 7, opened state as tile flag 0x40 sent to one player (`TouchedValhowlaPrize` 008acd70). Check the activation and the flag.
