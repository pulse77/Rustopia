# Native gameplay exchanges in the Rust client

Static comparison of the private 5.43 Windows PDB decompile under
`references/growtopia-5.43-usable/code/game` with the repository's Windows
5.63 dump audits. No original client was run for this comparison.

* **Door arrival**. In `Net/NetAvatar.c` around 12912, door entry changes
  zoom and freeze state. In `Component/GameLogicComponent.c` 17849–17892
  the arrival handler finds the target actor, applies its position, restores
  local zoom, unfreezes and plays the door or teleport sound.
  [5.63 dispatcher](../docs/research/5.63-audit/protocol.md#L47) at
  0x140564636 and [sound branch](../docs/research/5.63-audit/sound.md#L83)
  at 0x1405647b7 confirm packet 29 and the sound selector. The Rust handler
  reuses avatar correction and portal arrival tracking. Freeze release and
  the exact zoom sentinel arguments come from 5.43. The current camera
  approximates the transition with its default scale.
* **Trade**. `GUI/TradeMenu.c` 2465, 2625 and 2680 correspond to
  [5.63 0x1407c2510 and 0x1407c07d0](../docs/research/growfarm-gaps.md#L69).
  Accept already included the other player's item/count rows. The control now
  also sends the reverse toggle. Lock uses the local offer's server-confirmed
  lock bit. Price checks use the native action string only when the private
  server explicitly advertises `trade_price=1` in acceptance slot 5. This
  is a private capability flag. The native feature-10 release threshold
  remains unresolved and the client makes no live-price availability claim.
* **Water Bucket**. The 5.43 placement exception and the
  [5.63 request path](../docs/research/5.43-audit/5.63-check-world-interaction.md)
  allow an occupied target. [5.63 0x140ed7280](../docs/research/5.63-audit/gameplay.md#L173)
  has no corresponding packet-3 water toggle. The client now treats it as
  ordinary placement and reads authoritative water flags from tile updates.
  The production server's exact response sequence is still unverified.

Regression checks include `packet_29_positions_unfreezes_and_plays_the_door_sound`,
`modern_trade_capture_status_reset_and_cancel` and
`bucket_uses_normal_placement_and_water_is_a_tile_update`.
