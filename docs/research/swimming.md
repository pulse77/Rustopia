# Swimming and adjacent movement — 15 December 2026

The normal stroke is a fresh jump request while the avatar is sinking in water. Holding the key does not repeatedly reset vertical velocity. Releasing it while rising accelerates the return toward the next stroke. The contact test samples the center of the avatar collision rectangle, so the feet can touch water before swimming starts.

## Provenance

The reverse-engineer-anything MCP binary session reported no open target. The Ghidra bridge for GrowtopiaReversal-v2.994 returned [the decompilations](../evidence/swimming/) using explicit libgrowtopia.so (Android ARM64 2.994) and /WindowsGame/Growtopia v2-994/Growtopia.exe. A second program with the same Windows filename is 5.62, so paths matter. Each evidence filename is the static function address. No 5.62 offset is inferred. Windows 2.994 addresses below use image base 0x140000000. The [constant reads](../evidence/player-movement/windows-default-constants.json) and [prior controller pass](avatar-parity-research/controller-physics.md) support the decoded values.

## Movement graph

```mermaid
flowchart TD
  T[Map or complete tile update] --> F[Tile flag 0x400]
  R[Collision rectangle] --> C[Center lookup 1402461bc]
  C --> E[Environment 14024b4bc]
  F --> E
  E --> W[Wet byte +249]
  E --> D[Entry tick +14c and gear timer +162f]
  P[Subtype 20 state 1402468c8] --> G[Gravity 1402418a4]
  P --> H[Acceleration 140240ecc]
  W --> G
  W --> H
  D --> G
  D --> J[ProcessJumpKey 14024bcd8]
  W --> J
  K[Pending press and held state] --> J
  K --> G
  S[Support query 140242268] --> G
  S --> J
  G --> V[Vertical velocity]
  V --> J
  J --> I[OnJump 140244ee0]
  I --> M[Motion sweep and fractional remainder]
  H --> M
  V --> M
  M --> R
  I --> B[Pending packet flags]
  M --> A[Avatar pose and camera]
  W --> A
  A --> L[Water overlay and splash]
  F --> L
```

## Cross-platform decisions

| Stage | Recovered behavior and application |
|---|---|
| Environment | Windows 14024b4bc writes center tile +1bc8 and underwater +249 from flags at tile+8 bit 10. Missing tiles clear water. Entry and exit call separate render hooks. Rust samples at each movement substep and on draw. No foreground or background is required. |
| Vertical | Android NetAvatar::gravity 00a986fc and Windows 1402418a4 apply 0.3 to the modified gravity and the normal fall cap 400. Base gravity 1000 becomes 300. Releasing on ascent adds 5000 before scaling, hurt control can add 4250. Character state supplies gravity. Center item 0x1f10 has this gravity path even when dry. |
| Horizontal | Windows 140240ecc selects the plain underwater limit +280 instead of +270 for ordinary players. The default is 125 versus 250 on land. Windows 1402468c8 takes payload float +16 and bounds it at 0.01 and 1000. Existing directional cap and drag rules still apply. At 1200 acceleration and 17 ms, seven updates reach 125 and the eighth subtracts 20.4. |
| Gate | Android 00a96938 and Windows 14024bcd8 first honor support, ledge, extra jump or phase. Ordinary airborne fallback requires positive downward velocity or +162f, then water, center item 0x1a5c or active gravity jammer. The pending request is consumed once. Rust implements normal water strokes, preserving independent charge on a descending stroke. |
| Impulse | Windows 140244ee0 scales the normal -450 by 0.6 in water, giving -270. Item 0x1f10 also uses this impulse. Reduced gravity by itself does not confer swim eligibility. Accepted local water jumps OR 0x100000 and 0x80 into the next movement packet. Dry movement retains 0x80. |
| Motion and presentation | Existing bounds, platform, hazard and fractional displacement logic continues. Remote positions still interpolate network state. Arms, legs and face follow the native swim state, see [Swim animation](#swim-animation). The water texture is composited over the avatar, as in the supplied screenshot. |

## Remaining branches and evidence limits

- Equipment in Windows 14024b4bc can arm +162f at water entry. The timer expires after about 3000 ms with exceptions 0x1b54, 0x1d5e and 0x1d6a. Support can cancel it. 1402418a4 also has buoyancy overrides for 0x682, 0x684, 0x18b0 and 0x1d5c. The splash is recovered below. Modern clients remain unchecked.
- Other controller dependencies include glue bit 11 without a background, support category 0x80, conveyors, gravity jammers, gliding, phasing, knockback and extra-jump grants. This pass retains existing behavior for these interactions. It does not assign weather names or clothing to unverified state bits.
- Run cargo test --locked --offline swimming from client. The synthetic 8x8 pool exercises mid-water restrokes, release, dry transition, gravity and speed caps. The real Rust renderer writes target/swimming.png with supplied assets at 768x540 and zoom 3. The avatar starts at y=155 above the floor and is captured after ten 17 ms steps. The image shows appearance, while the velocity assertions check motion.
- Native 2.994 trajectories in and out of water are recorded and replayed, see `docs/evidence/parity-2994/`. No 5.62 packet validation is claimed.

## Swim animation

Recorded from the running 2.994 client on the private server (`docs/evidence/swim-animation/`, eight scenarios). `native_swim_replay` reproduces all 1,432 updates, 1,116 of them in the swim state.

* Windows 1400bec2c is animation state 14. The avatar enters it from the air state when its center tile is water and it is not standing.
* Both arms turn full circles, always half a turn apart. Per update the angle grows by `dt * 20 * speed / cap * 30` degrees, where speed is the length of the velocity and cap is the horizontal speed cap (125 in water). Sinking at 120 is about 590 degrees per second. A motionless avatar stops turning.
* The legs kick with the walking cycle, driven by the same `dt * 20 * speed / cap`.
* The face is cell 28 in water, also while standing or walking on the bottom. Walking on the bottom otherwise uses the ordinary walk with cap 125.
* Crossing the surface at speed 100 or more (1400b7ca4) throws ten droplets (particle 34) from the crossed edge of the new tile, within 80 degrees of one direction: back when entering, onward when leaving. `audio/splash.wav` plays unless a splash happened in the last 0.2 s. Nine recorded splashes match `cross_water`.
* Native draws no bubbles around an unequipped swimmer. The earlier Rust bubbles and its 65 degree side-to-side arm wave were invented and are gone.
* The avatar shadow is one even tone: the silhouette is blended once, not limb by limb.

Not covered: mounts, skateboards and other equipment branches of 1400bec2c, and nothing of the floating pose: see `clothing.md`, Surfing. Remote avatars use the same code with the default caps.

## Low gravity

Adjacent dry-air movement, from the same routines:

* Windows 1402418a4 multiplies gravity by 0.375 when the antigravity generator (4992) has tile bit 0x40 or the avatar's center tile is 6748 (0x1a5c). Otherwise Mars weather (7) multiplies it by 0.75. They do not stack.
* Windows 14024bcd8 lets either low-gravity source jump again in mid-air while falling. It grants the extra jump (+0x284) just before OnJump, which spends it when already airborne. The impulse stays -450 and the packet carries no swim bit.
* Center item 0x1f10 also grants the extra jump but gives no falling-jump eligibility.
* Rust falls back to the ANTIGRAVITY entry banner only when the map has no generator tile. The former provisional 0.5 factor is gone.
