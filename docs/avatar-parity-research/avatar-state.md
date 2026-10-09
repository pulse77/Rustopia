# Avatar and player state

Research date: 2026-10-09. This report contains **static Windows evidence**, not observed gameplay. Runtime observations belong in the shared runtime report. No client/server was launched by this research worker. Read together with [controller and physics](controller-physics.md), [camera and integration](camera-integration.md), and the shared index.

## Evidence and boundaries

AGENTS.md, the reverse-engineer-anything skill and native guide, `docs/player-movement-research.md`, `docs/world-loading-research.md`, and retained spawn/construction evidence were read first. The connected instance was confirmed as **GrowtopiaReversal-v2.994**, authoritative program `/WindowsGame/Growtopia v2-994/Growtopia.exe`, x86-64 PE, image base `140000000`. All Ghidra calls named the program explicitly. Addresses below are static VAs, not process addresses. Android arm64 `NetAvatar::OnRender` at `00a8f6a4` guided/corroborated the Windows render match; no Android offsets were transferred.

New raw responses are in [evidence/avatar](evidence/avatar/). `windows-construction-reused.json` is an unchanged copy of the pre-existing untracked `docs/evidence/avatar-controller/avatar/windows-construction.json`; `windows-spawn-reused.json` copies prior `docs/evidence/world-spawn.json`. Existing source files were preserved. Ghidra bookmarks at `14023dda8` and `14024bf34` were saved under `Growtopia2.994-AvatarParity`. No speculative types or renames were applied. A broad Android class-member query timed out; no result is claimed. Read-only HTTP xrefs used the live instance URL discovered from `list_instances` and the advertised `/mcp/schema` retained here.

Confidence: **confirmed static** means direct Windows writes/control flow, sometimes assembly corroborated; **interpretation** means a semantic name inferred from its use; **unresolved** means implementation must not invent a rule. Decompiled signatures and omitted register arguments are not reliable source declarations.

## Function/provenance map

| Role | Windows address | Raw evidence |
|---|---|---|
| Spawn callback | `1401ac03c` | windows-spawn-reused.json |
| Avatar constructor / base constructor | `14023cfa4` / `14025564c` | windows-construction-reused.json / windows-state.json |
| Register per-avatar callbacks | `14023fcd4` | windows-construction-reused.json |
| Register object / find by netID | `1402563c4` / `1402564a0` | windows-state.json / windows-render-deep.json |
| Remove callback / mark removed | `1401a5630` / `14023fcb0` | windows-render-remove.json / windows-render-deep.json |
| Manager update and removal sweep | `1402564e8` | windows-correction-manager.json |
| Avatar destructor / deleting wrapper | `14023d9e0` / `140253b74` | windows-render-deep.json / windows-render-remove.json |
| Avatar main render / overlay render | `14023dda8` / `14023df0c` | windows-lifecycle.json |
| Avatar renderer / core layered draw | `1400d9d1c` / `1400da838` | windows-render-remove.json / windows-render-deep.json |
| Initialize render state / copy avatar state | `1400a9018` / `1400a9a98` | windows-render-remove.json / windows-render-deep.json |
| Update animation | `1400aada0` | windows-animation.json |
| Idle / walking / airborne / enter walk | `1400bf0d4` / `1400bfff0` / `1400bf68c` / `1400c4fb4` | windows-animation-common.json / windows-correction-manager.json |
| Set clothing / rebuild render equipment | `14024bf34` / `1400a8bfc` | windows-state.json / windows-render-remove.json |
| Set position correction | `140243b90` | windows-correction-manager.json |

## Construction and complete spawn flow

1. `OnSpawn` registration in the existing connection acceptance routine (`docs/evidence/server-connection/accept-1401a33a4.c`) binds `1401ac03c`. It first requires `GameLogic+128` world pointer. It parses a text record: spawn, type, posXY, netID, userID, name, country, invis, mstate, smstate, colrect, optional battle/bflag/bscore.
2. The allocation path is nested under successful netID/invis/mstate/smstate/colrect parses and `spawn == avatar`. Position starts `(0,0)` before optional parsing. It allocates **0x1ca0 bytes**, calls `14023cfa4`, then allocates a separate 0x30-byte object constructed by `14025ca10`; its exact ownership/use requires assembly follow-up because the subsequent initializer decompilation loses a parameter.
3. The constructor installs the NetAvatar vtable at **1403615c0**, initializes encoded zero velocities, grounded byte true, clears controller/receiver/sender and nine clothing IDs, and establishes gravity **1000**, horizontal acceleration **1200**, maximum speed **250**, plus half-speed field **125**. The NetMoving base initially gives width/height **50/50**; these are not the final network-spawn dimensions.
4. Apply invisibility and mstate/smstate; register per-avatar RPC callbacks via `14023fcd4`; assign netID (`+48`), name, country and userID (`+1e4`). Initialize optional battle metadata. The per-avatar renderer state is initialized by `1400a9018(avatar+3c8, avatar)` during callback setup.
5. For `type != local`, allocate **200 bytes** and construct `AvatarPacketReceiver` (`14023c09c`), attach through `140243ac0`. For `type == local`, allocate **0x30** local controller (`140254a5c`) and **0x90** sender (`14023ca28`), attach using `140240eb0` / `140243ad4`, and set `GameLogic+180 = avatar`. Thus locality is a composition difference, not merely a name/tag.
6. `1402563c4(GameLogic+148, avatar)` inserts the object into both an ordered list and a netID-indexed map. Manager-relative list head is `+18`, count `+20`, map root `+8`.
7. Call `140255c50(avatar, colrect.right-colrect.left, colrect.bottom-colrect.top)`. It writes `+10/+14`, plus derived values `+20=width/6.6`, `+24=height/1.3`. The spawn code does not copy colrect left/top as position offsets. Then copy posXY directly to `+8/+c` (pixels) and call `140254880`, which writes derived position fields `+18=x/6.6`, `+1c=y/1.3`.

Construction, callback setup, collection insertion, dimensions and position are distinct stages. A render snapshot initialized during step4 cannot be assumed to contain the final spawn location until the frame refresh copies the avatar again. This order should be tested for a first-frame visual discontinuity before implementation.

## Verified Windows structure slices

These are partial slices, not a recovered complete class declaration. Scalar encoding follows the prior movement research (`value = first_float - 0.5*fourth_float`).

| Avatar-relative offset | Static meaning |
|---|---|
| `+0` | vtable `1403615c0` |
| `+8/+c` | pixel world x/y |
| `+10/+14` | collision width/height, server colrect differences at spawn |
| `+18/+1c` | derived x/6.6, y/1.3; exact consumer semantics unresolved |
| `+20/+24` | derived width/6.6, height/1.3 |
| `+48` / `+4c` | netID / deferred-removal byte |
| `+131` | facing byte copied to render state |
| `+134/+138` | fractional collision movement remainders; prior movement evidence |
| `+184` | grounded byte; virtual getter `140253c68` |
| `+18c..198`, `+19c..1a8` | encoded vx, vy |
| `+1c0/+1c8/+1d0` | controller / packet receiver / packet sender |
| `+1e4` | userID |
| `+220/+221/+222` | invisibility and visibility privilege flags; role details partial |
| `+230/+234` | movement/modifier bitfields |
| `+250..25c`, `+260..26c`, `+270..27c` | encoded gravity, acceleration, speed cap |
| `+33c..34c` | nine u16 equipment IDs in wire vector order |
| `+350` | extra equipment/appearance ID from fifth clothing variant x; exact category unresolved |
| `+398` | appearance/color helper state |
| `+3c8` | embedded render/animation state |

Live root chain for controlled read-only validation: `app = read64(moduleBase+0x40a730)`; `game = read64(app+0xb10)`; `local = read64(game+0x180)`. The getter proving the middle link is `1400a6e70`. Check pointers and module identity on every run.

## Networking, corrections, equipment and removal

The callback initializer binds OnSetPos to `140243b90`, OnSetFreezeState to `14024704c`, OnKilled to `140245554`, OnSetClothing to `14024bf34`, OnNameChanged to `14024c878`, OnChangeSkin to `14024fa14`, OnAction to `14024fde8`, OnInvis to `140251398`, and several role/faction/guild/disguise/paint/other callbacks. Registration is confirmed; all handler semantics are **not** recovered merely by listing names. The camera/integration report owns dispatch scheduling and remote packet interpolation.

OnSetPos copies the first vec2 variant to x/y, zeros both decoded velocities, refreshes `+304` from a tile or -2, clears bytes `+185/+186/+1d9`, writes render animation state `avatar+165c` to **2**, and sets sender `+8c=1` if present. Local avatars additionally run an integrity branch and refresh derived position via `140254880`. There is no direct camera-snap call here. It does not visibly clear `+134/+138`, held/pending jump or grounded; do not treat it as a total physics reset.

OnSetClothing converts three vector3 variants' components to nine u16 IDs in order at `+33c..34c`; next variant supplies a packed skin color to `+398` helper; fifth vec3 x writes `+350`, y conditionally plays `audio/change_clothes.wav`. It copies the nine IDs into appearance state and writes the local `skinColor` app variable. If receiver is null, it also updates the local inventory/equipment representation (`GameLogic+1b0`). These local-only updates must not run for every remote avatar.

Clothing changes can affect mechanics: the handler checks item predicates for slots `+346/+342`, clearing `+162f` when neither qualifies, and item `+346 == 0x1568` changes encoded state at `+1c48/+1c58`. It resets four other encoded auxiliary scalars through `140247794`, then rebuilds render equipment through `1400a8bfc`. These are confirmed writes; assigning complete item names/effects requires the compatible item database and further predicate tracing.

`1400a8bfc` copies nine IDs to render-relative `+10..20`, copies avatar+350 to render+1030, updates equipment objects, rebuilds the `+1600..1608` object vector by per-item factories, and ORs object flags into `+1618`. A special five-item set substitutes a combined object. This is a modular equipment renderer, not one static sprite image. Slot semantic labels and the full special-item catalog remain unresolved.

OnRemove `1401a5630` looks up netID, invokes vtable slot+30 (`14023fcb0`), and clears the local pointer if it matches. The virtual routine marks `+4c=1` and invokes render-state cleanup. `1402564e8` first updates all nonremoved objects through vtable+20, then in a second pass removes marked objects from the netID map, invokes deleting destructor, unlinks list node and decrements count. Destructor `14023d9e0` deletes controller/receiver/sender, render state, appearance helpers and owned strings. This confirms deferred removal after the update pass, not immediate free in OnRemove.

## Frame-to-render and animation

The common tail of `NetAvatar::OnUpdate` (`14023e024`, prior retained evidence) is tile/effect follow-up `14024f870`, **copy avatar state `1400a9a98(avatar+3c8, avatar)`**, **animation update `1400aada0`**, packet-sender update when present, base update and local derived-position refresh. Consequently animation sees post-movement state; outgoing send follows animation in this avatar routine. See integration for outer-loop camera order.

Render-relative offsets below use `R=avatar+3c8`:

| Field | Meaning / producer |
|---|---|
| `R+1230/+1234` | collision rectangle center x / bottom y, copied by `1400a9a98` |
| `R+1238/+123c` | decoded vx/vy |
| `R+1240..124c` | collision rectangle snapshot |
| `R+125f/+1261/+1265` | grounded / underwater / facing |
| `R+1224/+1228` | avatar modifier bitfield copies |
| `R+1294` | animation state byte (`avatar+165c`) |
| `R+12b4/+12bc` | paired limb/bob values; semantic interpretation from usage |
| `R+12b8/+12c0` | paired target values |
| `R+12c4/+12c8` | angular pose values used by layered draw |
| `R+1314` | dt = GetDeltaTick / encoded1000 |
| `R+132c/+1330` | current visual scale |
| `R+1334/+1338` | target visual scale |
| `R+15d0/+15d8` | avatar pointer / netID |

The common state machine is confirmed by transitions: state0 idle dispatches `1400bf0d4`; if airborne it writes2 and calls `1400bf68c`; if grounded with nonzero vx and no equipment exclusions it enters state1 through `1400c4fb4` and runs `1400bfff0`. Walking returns idle at vx==0 and air at grounded==false. Air returns idle when grounded, or state14 and `1400bec2c` when underwater. State numbers for other poses are preserved in the raw switch but not all semantically named.

Unequipped walking advances paired values toward alternating **-2 and +1** targets by `abs(vx)*dt*20 / (R+135c)`, with equipment factors and pose branches. Thus animation cadence depends on speed, not simply wall-clock sprite FPS. The denominator is initialized to **400.0** by render reset 1400a8798 (windows-render-reset.json); later overrides, if any, remain unverified. Airborne rising sets pose selector `R+12d0=1`, targets+1 and angular targets200 degrees with rate900*dt; falling/nonnegative vy uses selector2, targets-2 and ordinary angular targets330 degrees at200*dt, with many item exceptions. Idle eases paired values toward zero at20*dt. Exact angular interpolation helper and all limb-to-texture mappings need follow-up.

Animation update clamps visual scales/targets to [0.01,2], approaches targets by2*dt ordinarily (4*dt in a particular state6 condition), maintains effect timers, updates equipment objects and dispatches state handlers. Visual scale is distinct from collision width/height and camera zoom. The `1400a9a98` copy chooses special visual target scales from tile/modifier/equipment branches; do not resize the collision box just because a visual scale changes.

`14023dda8` distinguishes local build-grid rendering from remote invisibility filtering. It invokes `1400d9d1c` with scale(1,1); that routine adds effects and calls core `1400da838` with embedded state. Core stores current render-state pointer, multiplies visual scale by caller scale, floors center/bottom anchors, dispatches layered drawing and equipment hooks, and invokes world-render sprite helpers. The full draw order, sprite atlas cells, occlusion and item-specific render hooks remain **partial**. Render entry is corroborated with Android; no screenshot-equivalence claim follows. Additional overlay pass `14023df0c` bounds-checks against map pixels and draws labels/overlays through `14024d534`.

## Coverage and pre-implementation validation

| Requested question | Coverage |
|---|---|
| Creation, spawn and local/remote composition | Strong static chain; first runtime frame not observed here |
| Player memory layout | Verified slices; not a complete struct |
| Remove ownership/lifecycle | Strong static mark/sweep/destructor chain |
| Position correction | Strong static writes; transport scheduling owned by integration |
| Equipment network update | Nine-ID/color path and render rebuild traced; catalog partial |
| Animation | Common idle/walk/air transitions and dt coupling traced; special states incomplete |
| Rendering | Entry/snapshot/layered architecture traced; exact atlas geometry/draw order incomplete |

Required validation scenarios: local and remote spawn with distinct IDs; altered colrect dimensions; spawn with omitted mandatory fields; first render after spawn; OnSetPos while holding jump and with nonzero fractional remainders; OnRemove during an update and local-player removal; two remotely updated avatars with equipment changes; idle/walk/air/landing poses at matched speeds and multiple frame rates; invisibility privilege combinations; zero/nonzero clothing IDs and color updates; visual growth/shrink without assuming collision resize. Record pre/post fields, packet timestamps and reference images together. The parent owns the one patched reference client and isolated fixture.

Consequential gaps before parity: complete animation-state naming and triggers; later walk-denominator overrides; limb atlas frames and exact layered draw order; full equipment predicate catalog and special render objects; duplicate netID behavior; auxiliary 0x30 spawn-object ownership; deferred callback lifetime around deletion; death/respawn animation and freeze semantics; first-frame/correction camera behavior. Static evidence supports a specification skeleton, **not exact runtime parity**.

