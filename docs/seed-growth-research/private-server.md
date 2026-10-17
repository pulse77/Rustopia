# Private fixture seed support

Update2026-10-17: the current seed/gameplay launchers use the splicing listener
on17340, with the captured Lava + Cave Background -> Lava Rock recipe.
The historical listener and deterministic growth/harvest scope below remain
documented for provenance. See [current splicing server](../seed-splicing/README.md).

The user authorized extending the supplied private server on2026-10-10.
Its source previously rejected action19. Changes are applied to
`GrowtopiaServer/server`, with a reviewable/reapplicable patch retained at
`title-client/server-patches/seeds.patch`. Original source snapshots are under
`title-client/validation/seed-server-original`; supplied assets, databases and
existing server processes were preserved. This is a validation-fixture change,
not a rewrite of the official server.

The updated executable is `GrowtopiaServer/server/login-listener-seeds.exe`.
It runs on **127.0.0.1:17230**, serving media on17231. The older listener on17091
continues running with its existing in-memory TEST world. New TEST changes and
inventories are in memory and survive leave/rejoin, but not server restart.

## Try planting

Open `title-client/run-seed-test.cmd` to launch the rebuilt Rust client against
the seed server. Join TEST, press Enter, send `/give 3 5`, and select Dirt Seed
from the inventory. Click an empty cell immediately above solid ground within
reach. Dirt Seed grows for31 seconds according to the selected modern catalog.
Select Fist and punch the mature tree, then walk over the dropped rewards.

If the seed listener is stopped, run `title-client/scripts/start-seed-server.ps1`.
It applies the retained patch idempotently, builds if the executable is absent,
and starts the listener without replacing the old17091 process.

## Server behavior and boundaries

- Load actions, collision classifications and explicit grow durations directly
  from the modern source database. The adapted wire catalog is kept separate.
  Source: `Growtopia v2-994/items.dat`, version26, SHA256
  `0482dec215c2a579e1dab182016d0d11c7fe24ec73f53243e871795a66230b2a`.
- Reject occupied, unsupported, bottom-edge and missing-inventory seed placement
  before inventory mutation. Support policy admits solid/platform/closed-door
  metadata; locks, conditional door states and broader support rules are pending.
- Consume one seed and broadcast subtype3 with the recovered fruit-count byte.
  Keep per-tile planting time and catalog grow duration on the server.
- Serialize extra type4, current elapsed age and fruit count in rejoined worlds.
  Broadcast subtype12 once at maturity. Server clock uses steady time.
- Reject immature harvesting. Mature fist use removes the tree through subtype12
  and creates ordinary dropped-object responses. Pickup uses the existing
  inventory flow, including capacity checks. Repeated harvest cannot duplicate
  drops; object-limit failure leaves the tree intact.

**Fixture policy:** exactly three base items and one returned seed, one-punch
mature harvesting and no gems. These are deliberate deterministic test rules;
official yield RNG, punches, gems, splicing and fertilizer are not recovered.
The existing fixture also lacks server reach validation. Client support does
not establish official-client runtime parity.

## Validation

The C++ self-test passes planting/support/occupancy rejection, precise maturity
boundary, one-time maturity broadcast, rejoin serialization, removal packets,
reward identity/counts, pickup and duplicate-harvest protection. Existing wire,
ordinary block and inventory checks also pass.

The rebuilt Rust executable passed a live ENet probe against the seed listener:
`/give` -> plant -> leave/rejoin with age preserved -> natural31-second growth
-> harvest -> walk into rewards -> collect three dirt and one seed. No original
game was launched. Probe and server logs are under
`title-client/validation/seed-server-live`.

Run the probe only against a fresh isolated TEST instance:

```powershell
.\title-client\dist\growtopia-rs.exe --seed-probe TEST --server 127.0.0.1:17230 --assets '.\Growtopia v2-994' --items '.\Growtopia v2-994\items.dat' --media-cache '.\title-client\validation\seed-probe-cache'
```

All86 Rust tests pass; the release build succeeds. Source changes introduce no
new dependencies. The standalone client remains independent of Growtopia.exe.
