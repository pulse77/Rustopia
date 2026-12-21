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
- **Oven, Life Goals and Telephone pages:** `Telephone::MakeTelephonePage` @006fb480. Check
  `text_scaling_string`, `add_button_with_icon` and `END_LIST`. The oven is placement only here.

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

- **Crystals:** the kind 21 tile extra is not sent, so the cluster is not shown.
  `CrystalSystem::SetupTileExtra` @0079c930.
- **Fishing:** no line or bobber animation. `ClientFishing::StartFishing` @007c39e0.
- **Item throws:** prizes go straight to the backpack; `ThrowItemAtPlayerFromPosition` is not sent.
- **Noclip:** no character-state bit is sent (`moderation.hpp`).
- **NPCs:** none exist yet.
