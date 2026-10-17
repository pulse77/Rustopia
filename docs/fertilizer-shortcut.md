# Instant fertilizer shortcut

Update2026-10-17: the client-side four-ID exception and local growing-tree
restriction below have been superseded by the recovered shared consumable path
in [consumable handling](consumables/README.md). The private server's instant
growth shortcut remains unchanged. Item-specific rejections now come from the
server; use attempts can still show the native puff/splash without consumption.

Implemented 2026-10-17 at the user's request as a deliberately trivial private
fixture rule. It is not recovered native fertilizer behavior. No original client
was launched or inspected for this change.

Relaunch `run-rust-2.994.bat`, join TEST, and use `/give 3 1` and `/give 228 5`.
Plant the Dirt Seed above ground, select Grow Spray Fertilizer, and click the
nearby growing tree. One spray is consumed and the tree becomes harvestable
immediately. Invalid targets and already mature trees consume nothing. Existing
client reach, cooldown, frozen/dead and lock checks still apply. The fixture
independently checks permissions, inventory and a growing ordinary tree.

The explicit supported action 8 IDs are 228 (Grow Spray Fertilizer), 1062 (Ultra
Grow Spray), 1778 (Deluxe Grow Spray), and 10672 (My First Grow Spray Fertilizer).
All use the same instant-growth rule. Their names/actions were decoded directly
from `Growtopia v2-994/items.dat`, version 26, SHA256
`0482dec215c2a579e1dab182016d0d11c7fe24ec73f53243e871795a66230b2a`.
Other consumables remain unsupported.

The client sends a subtype 3 use request and waits for independent subtype 12 tree
age and subtype 13 inventory responses. The server retains seed ID and fruit
count, sets age to growth duration and broadcasts maturity to the world. Only
the user receives the inventory debit. An initial-age field preserves the
result in serialization without subtracting from an unsigned clock near zero.
Further elapsed time and harvesting follow the existing fixture logic.

`title-client/server-patches/fertilizer.patch` retains the delta against the
current wiki-recipe server source. `apply-fertilizer-server.ps1` checks/applies it
idempotently. `start-fertilizer-server.ps1` builds a separate executable and
starts/reuses 127.0.0.1:17360 (media 17361), refusing to replace an older running
fertilizer build. The preexisting 17350 recipe listener was left running. Supplied
game binaries, assets, item data and existing running world state were preserved.

Validation:

- Rust suite: 179 passed, 6 opt-in tests ignored; release build passed.
- Client regression: target validation, cooldown, no predicted age/inventory
  mutation, and independent server age/inventory updates.
- Server self-tests: all four sprays, missing inventory, empty/block/locked
  targets, unchanged fruit count, actor-only consumption, repeat rejection,
  rejoin age near the clock origin, and immediate harvest.
- Explicit isolated two-client ENet test
  `fertilizer_live_matures_broadcasts_rejoins_and_harvests` passed on 17362:
  planting, use, actor consumption, observer maturity without observer
  consumption, leave/rejoin, immediate harvest and observer removal.
  Logs: `title-client/validation/fertilizer-server-1ab4a90635cf4c2c814cd417dd78ff2c/`.
  The isolated test listener was stopped after validation.

Native spray timing, animation, limits and official fertilizer rules remain
unverified. This shortcut is intended for the controlled private server.
