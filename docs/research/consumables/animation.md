# Consumable use feedback

Windows static recovery, 2026-10-17. Program identity was confirmed through
Ghidra MCP as `/WindowsGame/gameFiles/Growtopia v2-994/Growtopia.exe`, x86-64 Windows,
image base `140000000`. No native runtime observation was performed by this
worker. Existing OnBuild decompilation is retained separately at
`../seed-placement-animation/windows-on-build-1400b626c.c`.

`1400b626c` action8 returns before changing render action to5 (the ordinary
hand pose). Ordinary consumables emit effect1 at the exact tile center,
scale1. Water Bucket822 (`0x336`) instead emits effect36 at that center and
plays `audio/splash.wav`. Both particle calls are suppressed by render byte
`+1266`; splash audio remains outside that suppression. The constant-false
world restriction getter14029a7e4 means its permission branch does not run in
this supplied Windows build.

Fresh Windows assembly confirms effect36 expands ten type35 particles. Each
gets a random direction0..360 degrees, independent X/Y positions within8px
of the center, and child Add parameters angle=random, scale0. Type35 indexes
initializer byte table1401639fc[34]=0x1d and updater140169d38[34]=0x1c.
These tables are indexed by type minus one; normalized switch case numbers
are not particle type IDs. Evidence: `animation-add-water-instructions.json`,
`animation-init-table.json`, `animation-update-table.json` and
`animation-init-water-instructions.json` under `evidence/`.

Initializer140161e12 stores a1-second remaining lifetime and velocity
`(cos(angle),sin(angle))*60`. The scale1 fast-speed multiplier branch is not
taken because effect36's child scale is0. Existing Windows updater
`../punch-effects-research/140163b38.c`, normalized case0x1c, first integrates
the old velocity, decrements lifetime, then adds120*dt to vertical velocity
and writes its direction as rotation. Helper14008bb6c is the usual
atan2 vector direction in degrees (`animation-velocity-helpers.json`).

Render table14017785c[34] points to14016ffec. Focused assembly confirms atlas
cell(7,2), centered alignment1, both scale axes=remaining lifetime, angle from
particle+1c, and white tint with alpha=trunc(remaining*255). The tint expression
is `0xffffff00-trunc(remaining*-255)`; constant140338db4 is-255. Fresh records
are `animation-render-table.json`, `animation-render-water.json`, and
`animation-render-constant.json`. Existing type1 implementation and lifecycle
remain documented in `../punch-particle-correction/README.md`.

Implementation: `Player::begin_build_with_action` shares local/remote dispatch,
records outgoing build flags for local players, emits once for action8 and
queues splash through the existing avatar sound queue. It preserves an
already-active hand pose because the native early return does not clear it.
`InteractionEffects` uses its existing bounded512-slot priority100 pool for
puffs and droplets, so mixed effects preserve ordering and overwrite behavior.
`emit_native_particle` accepts known selectors1/36; unknown selectors return
false. `emit_native_particle_scaled` additionally preserves the caller's
type1 scale. Composite36 ignores this scale as native Add does.

Focused tests cover local/remote early return and movement flags, splash,
single emission, droplet count/ranges/speed/gravity/lifetime, and synthetic
atlas-cell/scale/alpha rendering. The first focused run passed4 consumable
tests (including the coordinator's two session tests); an additional renderer
test was added afterward for the coordinator's final full suite.

Limits: native global RNG sequence, exact millisecond scheduling, byte+1266
suppression mapping, positioned volume/attenuation, filtering/blending and
matched native runtime acceptance are not established. The existing xorshift
RNG reproduces the recovered random ranges. Other ParticleSystem selectors
remain unsupported; none are substituted with a puff.
