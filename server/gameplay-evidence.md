# Gameplay exchanges for the private server

This pass used the supplied Windows 5.43 PDB export for names and control flow,
then the recorded 5.63 Windows runtime-dump audits and live format notes for
the target protocol. References below are relative to
`references/growtopia-5.43-usable/code/game`. No native client was launched.
Packet offsets in this note exclude the outer four-byte message type.

* **Map entry.** `Component/GameLogicComponent.c` lines 16972–17034 read a
  time in milliseconds from X, adjust for half a round trip, and pass the
  integer parameter to the invite setting. The [5.63 dispatcher](../docs/research/5.63-audit/protocol.md)
  confirms map packet 4 at 0x140566b6f. Exact timestamp and invite field
  semantics remain 5.43-only until independently confirmed in 5.63. The
  server sends a wrapping monotonic clock and zero for invite blocking.
  [5.63 live format notes](../docs/research/login-flow/5.63-private-server-login-plan.md)
  identify map version 28. The extra six bytes follow the 16-byte weather
  trailer, as in the checked v28 reader in `client/src/world.rs`.
  Their values are opaque. This server uses zeros. The item catalog stays v27.
* **Doors.** `Net/NetAvatar.c` lines 12912–13017 start the transition.
  `Component/GameLogicComponent.c` lines 17849–17892 handle packet 29.
  The [5.63 protocol audit](../docs/research/5.63-audit/protocol.md) at
  0x140564636 confirms actor +4 and position +0x18. The
  [5.63 sound audit](../docs/research/5.63-audit/sound.md) at 0x1405647b7
  confirms +0x14 values 0 for doors and 1 for teleports. Same-world
  destinations send a single packet 29. The private mapping uses 1 for
  portal action 26 and 0 for ordinary doors. Cross-world destinations
  enter through a fresh map and spawn. Knockback keeps its own position
  correction. Exact server timing and cross-world redirects remain unverified.
* **Inventory.** `Component/GameLogicComponent.c` lines 16834–16866,
  17473–17507 and 17508–17616 match [5.63 cases 3, 13, 14](../docs/research/5.63-audit/protocol.md)
  at 0x1405650c7, 0x140565ca9 and 0x140566fec. Local placement and pickup
  already mutate inventory. Packet 5 replacing a tile has no such debit,
  so locks and special placements send one private 13 with byte 2 set
  to one. Splicing and fertilizer already carry that delta. Initial entry,
  rejected predictions and bulk transactions still use inventory snapshots.
* **Water Bucket.** The 5.43 occupied-tile exception for item 822 is
  [confirmed in 5.63 at 0x14057c858](../docs/research/5.43-audit/5.63-check-world-interaction.md).
  [5.63 water entry](../docs/research/5.63-audit/gameplay.md) reads tile bit
  0x400 at 0x14051c435. The native tile-change handler has no special
  bucket branch. This server consumes a bucket via 13 and sends the tile
  state via 5, keeping the foreground, lock parent and serialized extra.
  Toggling the bit and consuming one bucket are private policies pending
  a matched live exchange.
* **Trade.** `GUI/TradeMenu.c` lines 976, 2465, 2625 and 2680 correspond
  to [5.63 GetRemoteTradeDataAsString and button dispatch](../docs/research/growfarm-gaps.md)
  at 0x1407c07d0 and 0x1407c2510. Compare every repeated partner item row
  in order before accepting. Locking prevents changes to the sender's own
  offer. Changes reset both locks and acceptance. That policy and the final
  revision dialog are local choices. The explicit private capability
  `trade_price=1` enables a price inquiry, which reports that no local
  market exists. The native feature gate and market service are unverified.
