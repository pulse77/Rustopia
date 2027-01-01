# 5.43 audit: local player movement, physics, collision, jumping, swimming, hazards, doors, pathfinding

Date: 2026-12-19. Static, read-only comparison of the Rust client with the decompiled
**Windows 5.43** client (`references/growtopia-5.43-usable`, Ghidra 12.2 + PDB names). No client,
server or debugger was run. The project target is **5.63**: every difference below is a
difference from 5.43, which may be a later version change rather than a Rust bug. Rust comments
that cite 5.60/5.62/5.63 addresses were taken at face value and not re-checked here.

LockFloat constants: `m_val = key*0.5 + value`, so the value is the literal added in each
`dynamic initializer` (`NetAvatar.c:2-420`).

## 1. Summary

The ordinary walking, gravity, jump and collision core matches 5.43 closely. These match: every
tuning constant, the gravity function term by term, the glide item lists, acceleration with
drag, wind, the per-pixel sweep, the one-way/jump-through/jump-down rules and the contact
reactions (death, hurt, knockback, bumpers, springs). The largest gaps are behaviour Rust lacks:
death when the avatar is stuck inside a collidable tile, the double-tap dash (packet-45 bit 1,
which 5.43 names), Gravity Well pulling (item 6772), and the glide and double-jump network
flags. Another gap is the physics of a dead or `freeze=2` avatar: 5.43 keeps gravity and
collision running, and Rust stops them.

Counts over the 52 table rows: **Match 28 / Partial 16 / Mismatch 3 / Missing in Rust 1 row
(plus 14 missing features in section 3) / Rust-only 4**.

## 2. Comparison table

Rust paths are relative to `client/src/`. 5.43 paths are relative to `references/growtopia-5.43-usable/code/game/`.
Priority is the priority for aligning the client with 5.43/5.63.

| # | Rust item (file:line) | 5.43 counterpart (name, address, file:line) | Status | What differs (concrete) | Prio |
|---|---|---|---|---|---|
| 1 | Default movement params `avatar.rs:750` (accel 1200, speed 250, swim 125, gravity 1000) | `NetAvatar::NetAvatar` 140b6a770, `Net/NetAvatar.c:705-722` | Match | 5.43: gravity `+1000.0`, maxSpeedX `+250.0`, water `= maxSpeedX*0.5` (125), accel `+1200.0` | – |
| 2 | Physics constants `avatar_controls.rs:55-74` | LockFloat initializers `Net/NetAvatar.c:2-420` | Match | jump `C_INTIAL_JUMP_BOOST -450` (Rust 450), weak `*0.6` (270), release `C_PLAYER_FLOAT_POWER 5000`, hurt `(1-0.15)*5000=4250`, `C_MAX_FALLING_SPEED 400`, `C_PLAYER_DRAG 1200`, `C_LAVA_BOUNCE_POWER_X 300`/`_Y 800`, `C_BOUNCY_BOUNCE_POWER 500`, `C_TRAMPOLINE_BOUNCE_POWER_Y 800`, `C_MARS_GRAVITY_MOD 0.75`, jammer `0.75*0.5=0.375`, `C_UNDER_WATER_GRAVITY_MOD 0.3`, `C_PARASOL_GRAV_REDUCE_MOD 0.3`, `C_GHOST_SPEED 330` (`swimming.rs:104`) | – |
| 3 | `apply_character_state` `avatar.rs:185-210` | `NetAvatar::SetCharacterState` 140b8b6c0, `Net/NetAvatar.c:17987-18098` | Partial | Same: speed.x→maxSpeed, speed.y→gravity, pos.x→accel, `m_rotation`→water speed, both clamped to (0.01, 1000]. The gravity flip (old g>0, new g<0, vy<0 → vy=0) and the double-jump/extra-mod resets also match. Not modelled: pos.y→`m_knockBackPower` (punch knockback), `m_punchType`, hair/eye/pupil colours, punch/build range `byte_add/remove - 0x80` (may live in other modules) | Low |
| 4 | `apply_jump_flags` `avatar.rs:177-183` (packet 45) | `NetAvatar::SetCharacterExtraMods` 140b8b680, `Net/NetAvatar.c:17971-17985` | Partial | 5.43 names the bits: bit0 `m_IsChargedJump` (Rust ✓), **bit1 `m_HasDoubleTapDashMove`** (Rust ignores it; `jump-5.63.md` calls it "not identified"), bit2 `m_HasFastFallJump` (Rust drop jump ✓) | Med |
| 5 | Timestep: float `dt`, subdivided by `step_seconds 0.019` (`avatar.rs:741-768`) | `OnUpdate` 140b807b0 uses `BaseApp::GetDeltaTick()` (integer ms) `/1000`, one pass per frame (`Net/NetAvatar.c:12020-12023`, `gravity` :23715, `ProcessAcceleration` :13259) | Partial | 5.43 has one physics pass per rendered frame, with integer-millisecond dt. Rust uses fractional dt and splits long frames. The rounding and the cap-drag/gravity order on long frames differ | Med |
| 6 | Order inside the local step `avatar.rs:770-1075` | `OnUpdate` `Net/NetAvatar.c:12062-12700` | Partial | 5.43 order: ProcessTileWeAreOverLocalOrNot → ProcessFloor (:12284) → controller (gravity, then ProcessAcceleration) → pulling force (:12424) → ProcessSpecialTilesWereTouching (:12470) → ProcessTileWeAreDirectlyOver → ProcessJumpKey (:12481) → dash → object pickup → CheckMove (:12653) → ...ForTileEffects. Rust has the same core order but no pulling or dash. It runs the centre-tile effects (`hazards::process_center_tile`) after the move, which matches only the `...ForTileEffects` half. The `ProcessTileWeAreDirectlyOver` work (crush death, doors, portals) has no per-step counterpart (see §3) | Med |
| 7 | Floor probe `avatar.rs:787-812` + `contact()` `avatar.rs:2318-2380` (Support) | `ProcessFloor` 140b83960 `Net/NetAvatar.c:13555-13795` + `WorldTileMap::Collide` 140d1be40 `Server/WorldTileMap.c:2315` | Partial | Same: probe at y+1 only when vy ≥ 0; jump-through aligned when `(int)h+(int)y == top`; jump-down and one-way never floor. Differs: `Collide` scans **x-major** and returns the **first collidable** tile. If that tile is a misaligned jump-through, the avatar is *not* on solid even when a solid tile sits beside it. Rust scans y-major and skips non-hits. 5.43 also snaps y with `floorf(y)` on a jump-through landing when not a ghost (:13637). Rust does not | Low |
| 8 | Coyote frame `ledge` `avatar.rs:814, 964` | `m_bAllowJumpForOneFrameExtra`, `ProcessFloor` :13619-13623, cleared `ProcessJumpKey` :13906 | Partial | 5.43 grants the extra frame only when the y+1 probe misses while vy ≥ 0. When vy < 0, `m_bOnSolid=false` without the grant (:13607). Rust grants it on any ground→air change, including vy < 0 | Low |
| 9 | Landing resets `avatar.rs:815-831` | `ProcessFloor` tail :13776-13793 | Match | hurt flag cleared, `m_bOnSolid=true`, double jump re-armed when `m_flags` bit1, fast-fall re-armed. The jump counters are in row 34 | – |
| 10 | `Footing::land` `swimming.rs:47-60` | `ProcessFloor` ice/mud :13737-13780 | Match | Ice = type 29 or tile 5602 or (shirt 7408+hat 7410) or neck 8374 or shirt 9078 or feet 10404/14076 or worn `mSlipType==Slippery`. Feet 5418 or any `PreventsSlipping` cancels it. Mud = type 128 | – |
| 11 | Gravity block `avatar.rs:832-901` | `NetAvatar::gravity` 140b98fb0 `Net/NetAvatar.c:23517-23738` | Match | On solid with g>0, return early after vy=max(vy,0) and clearing fast-fall. g>0 terms: rising without jump or charge mode adds 5000, else hurt adds 4250; momentum `(1-m)`, `m*=0.5625`; glide ×0.3 once; jammer-on or tile 6748 (0x1a5c) ×0.375, else weather 7 ×0.75. Water or tile 7952 (0x1f10) ×0.3 on both g and the 400 limit (also for g ≤ 0). Surfing → 0,0. Fast fall ×15. Then `vy += g*dt`, clamp `≤limit`, and `≥-limit` if g<0 | – |
| 12 | `glides` `swimming.rs:179-193`, Leaf Propeller `swimming.rs:196` | gravity lists :23578-23662 | Match | Same IDs: hand 1020,1876,7034,7696,9424,10186,10714,11292,13694,14238; feet 3074,6372,7144,10666; hat 5278,5322,9132,13370,13610,14022; back 1762,1784,4880,5206,6758,8286,8552,9088,10718,10754; pants 4946; face `IsElepant` 7836–7842; hair 5482; neck 5200,10632,10634,11318; `m_flags2&0x40000`. Leaf Propeller (13610) skips the `m_flags&0x10000` gate in both | – |
| 13 | Glide/double-jump packet flags (none; `avatar.rs:849` only scales gravity) | gravity :23590-23656 (`|0x40000` hand item, `|0x80000` back item); OnJump :8175-8195 (`|0x80000` B-capes/7582, `|0x4000000` double-jump wings list) | Missing in Rust | Rust never sets `0x40000`, `0x80000` or `0x4000000`, so other clients will not animate parasols, wings or double-jump effects for the local player | Med |
| 14 | `buoyant` + water branch `avatar.rs:888-891`, `swimming.rs:197` | gravity :23697-23712 | Match | neck 1666/7516, hand 1668/6320: g = −400×0.03 = −12; when sinking g = −400×0.8 = −320 and vy capped to 400×0.1 = 40 | – |
| 15 | `Footing::enter_water`/`floats` `swimming.rs:66-99` | `ProcessTileWeAreOverLocalOrNot` 140b882a0 :16753-16796 | Partial | 5.43: surf if `IsSurfboard(hand|feet)`, feet 7518/7530, or the render-object vfunc +0x278. It ends after `c_WATER_LEVITATION_TIME 3000` ms unless feet 6996/7518/7530, and ends on ground. Rust timing and lasting feet ✓. Its ID list is the 5.63 one. Since 2027-01-01 the classes 12238 and 12878 and the files' `IsSurfboard` count too, for every avatar | Low |
| 16 | Horizontal input/accel `avatar.rs:903-937` | `NetControllerLocal::OnUpdate` 140b9a800 `Net/NetControllerLocal.c:167-280`, `ProcessAcceleration` 140b82e80 `Net/NetAvatar.c:13219-13300` | Match | ±`m_baseAccel`; `m_flags2` bit 11 reverses (Rust `state[1]&(1<<11)`); facing set per key, right wins. Ice ×0.15 when vy ≤ 0, hurt ×0.15. Integrate and clamp to ±limit, else accel=0. Input blocked when `freezeState!=NO` or `m_flags` bit 11 | – |
| 17 | `speed_limit` `swimming.rs:102-109` | `ProcessAcceleration` :13262-13290 | Match | water limit when underwater and not ghost; mud ×0.6; tile-over `TILE_FLAG_GLUED 0x800` with bg 0 ×0.5; ghost 330 overrides | – |
| 18 | Drag `avatar.rs:940-942` | `ProcessAcceleration` :13408-13414 | Match | `SetFloatWithTarget(vx,0,1200*dt)` only when accel==0 and not hurt and not ice | – |
| 19 | Wind `swimming.rs:112-131` | `ProcessAcceleration` :13419-13457 (`ITEM_TYPE_WIND`=60) | Match | along the arrow: <−100 → −100, [0,1000) → 1000, then clamp to ±limit; mirrored by tile flag 0x20 | – |
| 20 | Conveyor belt `stand_on` `avatar.rs:579-595`, `belt_step` `swimming.rs:136-144` (100 px/s whole pixels) | None in 5.43 `NetAvatar`. Only ECS `PlayerMovementSystem::OnConveyorBelt` 140b5efa0 `ECS/Systems/PlayerMovementSystem.c:606` (GroundSpeed ±150) | Rust-only vs 5.43 | Rust follows 5.62 140b06b40. 5.43's NetAvatar has no belt handling (type 144 = `ITEM_TYPE_CONVEYOR_BELT`) | Low (confirm 5.63) |
| 21 | `touch_tiles` `avatar.rs:433-461` | `NetMoving::ProcessSpecialTilesWereTouching` 140b9b3c0 `Net/NetMoving.c:323-425`; `WorldTileMap::GetAllNonEmptyTilesCollidedWith` 140d1e620 `Server/WorldTileMap.c:4128` | Match | dx=clamp((vx)*dt,±32), dy=clamp(vy*dt,−32,1), each rounded `floor(d+rem+0.5)`; dy=1 if 0 and on solid; x pass, then y pass. Tiles column-major with fg≠0 or `ON_FIRE 0x1000`, strict overlap; stop on false. Not modelled: `RobotSystem::CheckCollision`/`RobotProjectileSystem::CheckCollision` (:385-395) and the pull term | – |
| 22 | Lethal contact `avatar.rs:480-489` | `OnTileTouchedHorizontally` 140b7ed10 :10752, `OnTileTouchedVertically` 140b7f1b0 :10920, `OnTouchedDeadly` 140b7f690 :11086 | Match | type 6, type 45 active, or item `flags2` bit15 active; skipped when `m_flags` bit10; freeze=2, OnKilled (`|0x904`), `action|respawn_spike\ntileX|x\ntileY|y\n` (Rust `network/session.rs:1925-1930`). Airlock 6398 death visual is not in this path | – |
| 23 | Hurt classification `avatar.rs:491-499` | same functions :10788-10822 / :10958-11000 | Match | lava(16) or fire flag → burn `0x40`; acid(136) → `0x10000000`; pointy(25), lightning cloud(126) active, steam-lava-if-on(70) active → ouch `0x10000`; skipped when `m_flags` bit 9 | – |
| 24 | Horizontal knockback `knock_back(.., false)` `avatar.rs:603-628`, then `return Ok(false)` `avatar.rs:506` | `OnTileTouchedHorizontally` :10822-10842 then wall block :10849-10870 | Partial (confirm) | vx=−vx, and unless already hurt `ApplyMinimumForce(300)` ✓; no hurt flag set ✓. The decompile then continues into the collidable-wall step (`vx = hurt? -vx*0.01 : ice? -vx*0.7 : 0`) for the same tile. Rust stops after the knockback. The decompiler dropped this function's return values (see caveats), so it is unclear whether 5.43 zeroes the reflected speed | Med |
| 25 | Vertical knockback `avatar.rs:605-616` | `OnTileTouchedVertically` :10966-11012 | Match | g ≤ 0 → vy = −800×0.0625 = −50; vy<0 → −vy; else −800; `m_bOnSolid=false`; vx=0 → ±1 by facing; `ApplyMinimumForce(300)`; `m_bTouchedLavaOnLastBounce=true` | – |
| 26 | Bumper `avatar.rs:518-527`, `bounced` `avatar.rs:630-639` | `BumpedBouncy` 140b71450 :1382; `OnTrampoline` 140b7fc10 :11371-11433 | Match | angle tile-centre↔avatar-centre ×500; local: `m_bOnIce=true`, flags `|0x28000`, coyote off, `m_bJumpKeyDown=false` (Rust `slick`, `0x20000|0x8000`, `jump_dropped`) | – |
| 27 | Springs `avatar.rs:528-547` | `OnTileTouchedVertically` :11020-11060 | Match | types 7/108, or 3498 active; g>0, vy ≥ 0, bottom ≤ tile top; vy=−800; momentum `m=(shownVy/400)²`, vy=`m*1.5*−800`, capped at −531.25. Rust lacks the `jump held && vy<−10000 → −10000` cap (unreachable: max ≈ −1200) | – |
| 28 | Wall stop `avatar.rs:550-558` | `OnTileTouchedHorizontally` :10849-10870 | Match | `IsCollidable(..,true)` excludes jump-through, jump-down and one-way, as in `!matches!(2|5|7)`. Then vx = 0, or −0.7·vx on ice, or −0.01·vx when hurt | – |
| 29 | Climbing `avatar.rs:559-569`, `climbs` `swimming.rs:147-152` | `OnTileTouchedHorizontally` :10871-10910 | Partial | Same gear: hand 3588/8042, feet 3590/8018/9034/5440/7094, hair 5712 with `m_flags2` bit 8; tile-over type 145; vy ≥ 0 and not on solid → v=0, on solid. 5.43 also zeroes `m_jumpsSinceLastGround`, calls `OnWallHang`, reads worn items from local `PlayerItems`, and treats adventure tile 4700 (0x125c) as climbable with adventure item 1694 (0x69e). Rust adds `items.climbing` (5.63) | Low |
| 30 | Jump press and charge `avatar.rs:975-990` | `ProcessJumpKey` 140b84110 :13797-13830; `RequestedJump` 140b8a590 :17878; `SetJumpKeyState` 140b8c860 :19045 | Match | Charge += deltaMS/1000 (cap 1) while held at vy==0. Press fires once (`m_bRequestedJump` cleared every update). Charged mode fires on release with time>0, then time=0 | – |
| 31 | Jump eligibility `avatar.rs:966-999, 1043-1046` | `ProcessJumpKey` :13836-13895 | Match | `OnSolid` / coyote / double / fast-fall / ghost; or (vy>0 or surfing) and (underwater or tile 6748 or jammer on). Jammer, tile 6748 or tile 7952 grant the double jump first. `0x100000` when underwater, `0x80` always | – |
| 32 | Jump velocity `avatar.rs:1028-1041` | `OnJump` 140b7aa60 :8146-8252 | Mismatch | **5.43 skips the lift entirely when gravity < 0** (:8148 `goto LAB_140b7b3fc`); Rust always sets vy=−450/−270. Weak jump (underwater, mud, hay 5108, snow 5396 without 5420, tile 7952) ✓; charge ×1.25 ✓ | Med |
| 33 | Air-jump spending `avatar.rs:1010-1026` | `OnJump` :8150-8172 | Match | airborne (coyote included) clears double jump; fast-fall available → `isPerformingFastFallJump`; ghost mid-air without a charge gives no lift (mods excepted) | – |
| 34 | Jump counters `air_jump_run/record` `avatar.rs:816-818, 1000-1008` | `m_jumpsSinceLastGround`/`m_maxJumpsSinceLastGround`: OnJump :8238, :8250; ProcessFloor :13781-13787; climb :10906 | Mismatch (vs 5.43) | 5.43 increments on **every** normal jump, ground jumps included, except on tile 6748. It resets to 0 on any weak jump and on climbing, and the landing takes the max. Rust counts only airborne non-granted jumps (5.60 trace) | Low (confirm 5.63) |
| 35 | `soft_ground` `swimming.rs:156-175` | `GetTileWeAreStandingOn` 140b77430 :5131-5182 | Match | probes the centre, left and right−1 at bottom+1 for the first collidable tile | – |
| 36 | `sweep` `avatar.rs:1133-1176` | `NetMoving::CheckMove` 140b9ade0 `Net/NetMoving.c:52-242` | Match | `floor(d+rem+0.5)` with remainder kept, 1-px steps, x then y; bounds `(int)x+step` and `(int)(y+step)` against `0` and `size*32`; the first blocked step ends the axis; velocity untouched | – |
| 37 | `contact()` sweep rules `avatar.rs:2343-2366` | `AddTilesThisAreaCollidesWith` 140d18b70 `Server/WorldTileMap.c:232`; `collideX`/`collideY` `Net/NetMoving.c:472/501` | Match | one-way (5) only on the x pass, blocking against the flip (`flags&0x20`); jump-down (7) only on upward y; jump-through (2) only downward with `(int)h+(int)(y+step) == top+1` | – |
| 38 | `World::solid_for` `world.rs:517-534` | `Tile::IsCollidable` 140ccc830 `Server/Tile.c:6735` | Partial | ✓ 3/10 public or editor, 4 IF_OFF, 9 IF_ON, 6 VIP lock key. Differs: **12 CLOUD** uses `TileExtra::isCloudCollidable>0` (Rust: always solid). **8 ADVENTURE**: 4698 passable with item 1696 (0x6a0); 12982 passable unless death-respawn timeout; 4706/4710/4744 flip between IF_OFF and IF_ON on brazier/idol/tomb state (Rust: only `!open`). **10 FACTION** war rules. **13 FRIENDS** uses `IsAllowedThroughFriendsEntrance` (Rust: public flag only). **11 GUILD** role thresholds | Low |
| 39 | Ghost movement `avatar.rs:1051-1060` | `OnUpdate` :12662-12699; `ProcessFloor` :13586-13603 | Partial | x free, clamp [−32, w·32] ✓; y free while jump held ✓, else `Move(0,dy)` ✓. Missing: the **down key** (`m_bDownKeyDown`: free y, `m_bOnSolid=false`, no floor) and the ghost floor clamp `y ≤ mapH*32 − h` every update | Low |
| 40 | Dead / `freeze_state 2` `avatar.rs:689-692, 734, 408-415` | `OnUpdate` gates :12284 (`!= YES`), :12444 (`== NO`), :12652 (`!= YES`); `NetControllerLocal::OnUpdate` :270; enum `C_PLAYER_FREEZE_YES_WITH_GRAVITY=2` | Mismatch | 5.43 freezes completely only in state 1. In state 2 (death, server freeze-with-gravity), ProcessFloor, gravity, drag and CheckMove keep running, so the corpse falls and slides to rest. Input, contact and jumps stay off. Rust stops all physics when `dead` or `frozen` (state 1 or 2) | Med |
| 41 | `correct` `avatar.rs:308-328` | `OnSetPos` 140b7e130 `Net/NetAvatar.c:10288-10378` | Partial | ✓ position, v=0, hurt cleared, no-lerp. 5.43 also clears `m_bOnIce` and `m_bOnMud` (Rust keeps `footing.slick/sticky` until next landing), records `m_lastPortal` = tile-over index, and sets render action 3 | Low |
| 42 | `killed`/`respawned`/`set_freeze_state` `avatar.rs:384-415` | `OnKilled` 140b7b460 :8257; `OnSetFreezeState` 140b7e010 :10213 | Match | `0x904` on death; freeze 2→0 calls OnRespawned | – |
| 43 | `cross_water` `avatar.rs:362-383` | `ProcessTileWeAreOverLocalOrNot` :16753-16797 (`AvatarRenderData::SplashTile` on each wet↔dry change) | Partial (confirm) | 5.43 calls SplashTile on every transition. Rust gates on speed ≥100 and 0.2 s quiet (2.994 traces). That gate may sit inside SplashTile (not read) | Low |
| 44 | `idle_resend_check` `avatar.rs:1303-1328` | `ProcessTileWeAreOverLocalOrNot` :16735-16748 | Match | tile below the centre of type 6/7/24/108 or collision 0, or centre 3498 active → `ForceSendOfNextPacket` after 2000 ms | – |
| 45 | Timed hazards `hazards.rs:32-57, 206-298` | `ProcessTileWeAreDirectlyOverForTileEffects` 140b87d40 :16309-16515 | Match | 5666: 3000 ms, lethal 1001–1999. 5238/6402/7116/8526/8712: 3000, lethal 1001–1499, cowl 5234 protects. 10208: 1500, lethal 501–749. 5240: 3000. 7286 (tile above): 2000, lethal 251–1249 except fg 6. 7524 active: 2000 | – |
| 46 | `hazards::spring` `hazards.rs:164-203` | `OnTrampoline` 140b7fc10 :11371-11433; Steam Launcher :11052-11058 | Match | sound every 150 ms (`CanPlayAudioAgain` 140b71620, `+0x96`), effect timer, splashes ±10 px for 1002/7882, 3498 clears `0x40` and sends `RequestTileActivate` | – |
| 47 | Door/gate passage frames `avatar.rs:2402-2428` | `...ForTileEffects` :16330-16340 (`m_bEffectTriggered`) | Partial | 5.43 uses only the **centre** tile, and only while it is *not* collidable for the player. Types: 3, 6, 11, 13, plus items 4834/4836/4838. Rust uses every overlapped tile of types 3/6/11, regardless of access. Visual only | Low |
| 48 | Slime (Rust "ghost block") `avatar.rs:577-579`, `network/session.rs:1890-1897` | `ProcessFloor` :13722-13726 → `RequestModFromTileOn` 140bcb5f0 (packet 46, item 3728) | Partial | 5.43 type 135 = `ITEM_TYPE_SLIME`. It sends only when `m_flagsMay2019` bit 9 is clear; Rust has no such gate | Low |
| 49 | Remote avatar step `avatar.rs:693-733` | `OnUpdate` remote branch :12779-12800 | Partial | on-screen → clear sub-pixels and `Move` (ghost adds directly) ✓; off-screen → add directly ✓. 5.43 also adds directly when `App::m_graphicDetail < 0.1` | Low |
| 50 | `mod_menu/pathfind.rs` (A*, walk/jump planner) | `AStar::Generator::findPath` 140c13eb0 `PathFinder/AStar.c:299`, `GeneratorWithTileMap` `PathFinder/AStarTileMapCollision.c` (used by `Utils/StateMachineUtils.c:644`, NPC/ECS) | Rust-only | 5.43 has no player pathfinding. Its A* serves state-machine NPCs (solid = `TILE_COLLISION_SOLID`, optional gravity floor check). No parity requirement | – |
| 51 | Mod controls: fly, noclip, air jumps, tuning scales, `HurtResponse` (`avatar_controls.rs`, `avatar.rs:1087-1124`) | none | Rust-only | Defaults equal native (`Controls::is_native`) | – |
| 52 | Slingshot Block 16498 `avatar.rs:165-169, 1033-1040, 912-915` | none in 5.43 | Rust-only vs 5.43 | 5.63 feature (`jump-5.63.md`) | – |

## 3. Missing in Rust

1. **Death when stuck inside a collidable tile.** `ProcessTileWeAreDirectlyOver` 140b845b0,
   `Net/NetAvatar.c:14114-14125`: for a non-ghost, if the centre tile is collidable
   (`Tile::IsCollidable(...,true)`) and `DoesWorldRectCollide` with the avatar rect, call
   `OnTouchedDeadly(tile)`. That kills the avatar and sends `action|respawn_spike` with the tile.
   This covers a gate or VIP closing on the avatar, IF_ON/IF_OFF toggles, and a block placed
   inside it. **High.**
2. **Double-tap dash.** `ProcessDoubleTapInput` 140b83790 (:13461-13553) and `OnUpdate`
   :12483-12519, enabled by packet-45 bit 1. A tap must be ≤ 0.5 s, and the second tap must
   come within 0.5 s. The dash then holds `SetSpeed(±700, vy)` for 250 ms (`0xfa`), with
   particles 0x1dd/0x1c8, and resets to vx=0 when it ends. **Med.**
3. **Gravity Well pull.** `NetAvatar::ContributePullingForceToSpeed` 140b99c20
   (`Net/NetAvatar_GravityWell.c:2-136`) over `WorldRenderer::m_ActivePullingMachineTiles`
   (item 6772 / 0x1a74 with flag 0x40, `WorldRenderer.c:3830`). Pull = normalize(tile − centre)
   × 60. The x part is ×3 while falling. y<0 is dropped when |dy|<|dx| or |dx|>16, and y<0 is
   ×7 when |x|<|y|. Range is `m_TileRange*32`. Within 16 px the avatar snaps: no x pull, and
   y = −vy when falling. A y-collision while pulled up zeroes vy (:12656-12660). It is skipped
   on a main door or checkpoint, or when render action is 10. **Med.**
4. **Glide/wings/double-jump packet flags** `0x40000`, `0x80000`, `0x4000000` (row 13). **Med.**
5. **Corpse / freeze-with-gravity physics** (row 40). **Med.**
6. **Auto-run clothing.** `NetControllerLocal::OnUpdate` `Net/NetControllerLocal.c:190-215`:
   face 4260 (0x10a4) or feet 9420 (0x24cc) force constant movement in the facing direction.
   **Low.**
7. **Held-direction timeout.** `Net/NetControllerLocal.c:228-260`: a direction key held more
   than 16 s (`(now − m_farmTimer[i].m_timeOfLastPress)/1000 ≥ 16`) is released through
   `ArcadeInputComponent::SetDirectionKey(..., false)`, except with auto-run. **Low (confirm
   5.63).**
8. **Pet-battle input lock.** `Net/NetControllerLocal.c:200-207`: `m_petBattleID ≥ 0` clears all
   direction keys. **Low.**
9. **Down key** (`SetDownKeyState` 140b8c7b0) for ghost descent and floor skip (row 39). **Low.**
10. **Robot collisions** `RobotSystem::CheckCollision` and
    `RobotProjectileSystem::CheckCollision` in `NetMoving.c:385-395`. **Low.**
11. **Growga bump / dungeon update.** `OnGrowgaBump` 140b7a640 and `m_bBumpedByGrowga`
    (`OnUpdate` :12471); `OnUpdateDungeon` 140b82540 when `IsDungeonWorld(0xd9)`. **Low.**
12. **Adventure climb tile** 4700 with item 1694, and adventure collision states (rows 29, 38).
    **Low.**
13. **ECS movement** (`ECS/Systems/PlayerMovementSystem.c`, used for terraform type 25 worlds
    via `PlayerControllerCmp`, `SetCharacterState` :18088-18097). It is a separate controller
    (conveyor GroundSpeed 150, own `OnTileHot` / `OnTileBounce`). Not audited. **Low.**
14. Anti-cheat `MessageHandlerT4` reports (spike/lava stand counters, constant checksums, timer
    checks) are deliberately absent. They are listed only for completeness and should not be
    reproduced.

## 4. Needs 5.63 confirmation

- **OnJump with negative gravity** (row 32). Does 5.63 still skip the lift when g<0? Rust's
  comment on 5.63 `140530170` covers gravity only.
- **Horizontal hazard knockback, then the wall stop on the same tile** (row 24). Needs the
  return value of 5.63 `OnTileTouchedHorizontally` (140512ac0) in the disassembly.
- **Packet-45 bit 1 = double-tap dash** (row 4, §3.2). Check 5.63 `+0x1b2` users and the
  ±700 / 250 ms constants.
- **Dead and freeze-2 physics** (row 40). Check the 5.63 `OnUpdate` freeze gates.
- **Jump counters** (row 34). 5.43 semantics differ from the 5.60 trace Rust follows. It matters
  for the ping-reply value.
- **Conveyor belts in NetAvatar** (row 20). They are absent in 5.43 and present per the 5.62
  citation.
- **Timestep** (row 5). Check whether 5.63 still integrates once per frame with integer-ms
  `GetDeltaTick`.
- **Floor-probe scan order** (row 7), x-major and first-collidable-wins. Probably unchanged.
- **Glide flags** `0x40000`/`0x80000`/`0x4000000` and their item lists in 5.63.
- **Gravity Well** item 6772 behaviour and constants (60, ×3, ×7, 16 px).
- **Crush death** (§3.1) in 5.63 `ProcessTileWeAreDirectlyOver`.
- **16 s held-key release** and the auto-run items 4260/9420.
- **Surf item list** (row 15). Checked: the list is that of 5.63 `14051c465`.

## 5. Caveats

- **Static only.** These are decompiler results for 5.43. Nothing was run or traced, and no
  numbers were checked in disassembly beyond what the C shows. LockFloat literals are
  unambiguous. Values passed through indirect calls were not relied on.
- **Missing return values.** `OnTileTouchedHorizontally` and `OnTileTouchedVertically` are
  declared `bool`, but the decompile shows no `return` statements. Several early-exit bodies are
  empty, for example `if ((this->m_flags & 1) != 0) {}`, which probably hides a ghost early
  return. The loop in `ProcessSpecialTilesWereTouching` stops on a false return, so which tiles
  stop the scan is not visible here (row 24).
- **Broken branch in OnJump.** The hay/snow standing check (:8203-8211) decompiled into two
  branches with the same target. The weak-jump reading (5108, or 5396 unless feet 5420) is
  inferred from the Rust code and the 5.63 note in `docs/research/jump-5.63.md`.
- **Slot indices.** The Rust slot constants (`swimming.rs:34-42`: 0 hat, 1 shirt, 2 pants,
  3 feet, 4 face, 5 hand, 6 back, 7 hair, 8 neck) are assumed to match 5.43 `clothingItems[]`.
  This is consistent with `PlayerItems::GetClothingIDByBodyPart(HAND/SHOES/HAIR)` in the climb
  check.
- **Version scope.** Rust work cited as 5.60/5.62/5.63 (slingshot, belts, the climbing item
  flag, the 5.63 surf list, drop jump) is reported as a version difference, not as a bug.
- **Out of scope.** Remote-avatar interpolation (`AvatarPacketReceiver`) and packet layout were
  only touched where they share code with local physics.

## Implementation status (avatar movement)

Date: 2026-12-20. Code changes in `client/src/avatar.rs`, `swimming.rs`, `avatar_controls.rs`,
with small hooks in `network/session.rs` (frame timer) and `runtime.rs` (down key). Regression
tests: `client/src/avatar_movement_563_tests.rs`. 5.63 evidence comes from disassembly of the
5.63 runtime dump (`Growtopia-5.63-runtime-*.analysis.bin`, base 0x140000000); nothing was run
against the original client or a server. Item metadata: installed
`%LOCALAPPDATA%\Growtopia\cache\items.dat`, version 27, 16622 items, SHA-256
`19d38a61529fe774ebd31355ec2c7459e9b76f830dd9aa4f833c276503ea862`, read in place. The Gravity
Well range uses its `m_TileRange` (items.dat v10 field) from the loaded catalog.

| Item | Status | 5.63 verification |
|---|---|---|
| Double-tap dash, packet 45 bit 1 (row 4, §3.2) | Done | Verified. `ProcessDoubleTapInput` 140517520 (same logic as 5.43) runs for left (+0x1c4) and right (+0x1c5) after `ProcessJumpKey` (140515883/140515898). 140515902: `GetTick() - tick < 0xfa` → `SetSpeed(±700, vy)` (700 at 0x1415f15c0, negative when vx < 0), else reset and vx = 0. Packet 20 clears the flag bytes. Dash particles 0x1dd/0x1c8 are not drawn |
| Gravity Well pull (§3.3) | Done | Verified. 140530ea0: 60 (0x14154bc60), ×3 (0x14152ab24), ×7 (0x14152ab40), 16 px, range `m_TileRange`×32. `OnUpdate` 14051563c skips it over a main door (action 13) or checkpoint (27); the 16-px snap and the y-collision stop (140516016) match 5.43. Active set = item 6772 with tile flag 0x40 (140468093). The render-action-10 skip is not modelled |
| Freeze state 2 / dead physics (row 40, §3.5) | Done | Verified. ProcessFloor runs when freeze ≠ 1 (14051520c), move when ≠ 1 (140515e8a), gravity and drag when ≠ 1 (140531c5f); input, contact, jumps and dash need freeze 0 and not `m_flags` bit 11 (140515738, 140531b0a) |
| No lift from OnJump with gravity < 0 (row 32) | Done | Verified. 14050e5aa skips the lift after the sound and jump pose; nothing is spent or counted; 0x80 is still sent |
| Glide flags 0x40000 / 0x80000 (rows 12-13) | Done | Verified. 140530170 item groups as in 5.43; the hat 13610 (Leaf Propeller) and neck 5200 checks skip the bit-16 gate. Sent while gliding (falling, jump held, dry, positive gravity) |
| Airborne jump flags 0x80000 / 0x4000000 (row 13) | Done | Verified. OnJump 14050e65d: back 7582 or 8576–8582 → 0x80000; the hand/back/neck wing lists (plus back 7676–7682, 140669520) or `m_flags` bit 1 → 0x4000000. The 5.63 lists are longer than 5.43's |
| Timestep: one pass per frame, whole ms (row 5) | Done | Verified. `GameTimer::Update` 140838460: delta in whole ms, capped at 100, averaged over 8 frames and truncated, 1–4 ms carried; `OnUpdate` uses `GetDeltaTick/1000` once (140514a1c, gravity 140530a27). `Players::game_timer` produces the delta; `Player::step` runs once. `PhysicsTuning::step_seconds` now defaults to 0 (no split); the mod menu can still set a split |
| Floor probe scan order and jump-through alignment (row 7) | Done | 5.43 only, unverified in 5.63: x-major `Collide`, first collidable tile wins, misaligned jump-through → not on solid, aligned → `floorf(y)` |
| Coyote frame only on a probe miss (row 8) | Done | 5.43 only, unverified in 5.63 |
| ProcessFloor vertical-speed gate | Match | Verified. 5.63 1405177b9 tests the LockFloat vy (`[+0xfc] − 0.5·[+0x108]`) < 0, the same `vy < 0` as 5.43 and Rust |
| Ghost down key and floor clamp (row 39, §3.9) | Done | Verified. Ghost move 140515e97 (down → off the floor, free y); ProcessFloor 14051772c-1405177b3 clamps a local ghost to `y ≤ mapH·32 − h` and returns while down (+0x1a8) is held. The down key comes from Arrow Down / S in `runtime.rs`. The older test that let a ghost fall below the map was corrected |
| Auto-run clothing (§3.6) | Done | Verified. 1405319f0: face 4260 or feet 9420 |
| 16-second held-key release (§3.7) | Done | Verified. 140531b4e: `(now − press)/1000 > 15` and no auto-run → `SetDirectionKey(false)`. The press time is stamped on each key-down edge; whether OS key repeat restamps it natively is unverified |
| Jump counter +0xd0 / +0xdc (row 34) | Done | Verified. OnJump 14050ed5c: weak jump, active Gravity Jammer or centre tile 6748 → 0, otherwise +1 (ground jumps included); landing 140517dc7 keeps the max and clears the count; climbing clears it (140512fb3). This replaces the 5.60-trace semantics |
| Horizontal hazard knockback then wall stop (row 24, §4) | Resolved, no change | Verified. 5.63 `OnTileTouchedHorizontally` 140512ac0 returns false right after the knockback, so the wall stop does not run for that tile. Rust's `return Ok(false)` matches |
| Climbing extras (row 29) | Partial | `m_jumpsSinceLastGround` reset added. Adventure tile 4700 with item 1694 not done (adventure state not modelled) |
| Cloud / adventure / faction / friends / guild collision (row 38, §3.12) | Not done | Lives in `world.rs::solid_for`, outside this pass's file scope |
| Pet-battle input lock (§3.8) | Not done | The client has no pet-battle state (5.63 reads +0x36e4) |
| Robot collisions, Growga bump, dungeon update, ECS movement (§3.10, 3.11, 3.13) | Not done | Separate systems not modelled |

Remaining gaps: none of the above was compared with a running 5.63 client; the timing items
(dash length, timer smoothing, 16-s release) need a native capture before parity is claimed.
