# Inventory, trading and equipment checks

The launcher builds a copied listener with scripts/server/modern559-patch-fixture.py. The supplied listener sources and data stay unchanged. Restart an older running listener through the launcher to pick up these changes.

## Behavior

- Tile placement still requires edit access. Punch requests play a hand animation and leave damage and lock removal to the server. Object transfers retain inventory limits and the client still checks pickup overlap, collision and object age.
- In the modern fixture, select Trade on each other within 30 seconds. Each participant offers up to four distinct items in selection order. Selecting an existing stack toggles it out. Changing either offer resets both approvals. Both sides may be empty. Both players must still confirm the final revision before either inventory changes.
- The modern fixture uses 100 inventory slots. Wheel input below the quickbar moves one inventory row at a time. The 30-second invitation lifetime and inventory size are fixture choices.
- Modern item action 20 sends an equip request. The fixture reads clothing type at byte 19 in the common primary prefix. The avatar uses the nine OnSetClothing entries, with paired shoe rows and ordinary atlas cells for the other layers. Specialty offsets, sleeve animation, effects, alternate bodies and extra accessory slots are unverified.

## Verification

The catalog is GrowtopiaServer/GrowtopiaGame/items.dat version 26, SHA-256 8002E037237735170EBC0D5B6210D8E4904CF9F460006DB38D9494B570CDCE3C.

Run cargo test in client. With a fresh isolated modern listener running, set GT_FIXTURE_PORT to its UDP port and run cargo test modern_trade_loopback -- --ignored. This exercises two Rust guests, remote clothing, a new shirt, reciprocal requests, ordered slots, quantity, removal, empty acceptance, cancellation and a completed one-sided transfer. Compile server/support/world_permissions_test.cpp with C++17, MODERN_FIXTURE defined and the copied fixture-source include path to check guest pickup, drop and denied damage. Its default build still checks the unmodified supplied listener.

These are Rust and private fixture checks. No matched native runtime comparison was performed.
