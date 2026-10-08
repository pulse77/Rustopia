# Player movement: first static recovery pass

Date: 2026-10-08. Scope: local input, avatar update, acceleration/gravity/jump, collision stepping, and movement packet construction. This is research for extending `title-client/`, not an implemented or validated controller.

## Evidence and target

The live Ghidra project was `GrowtopiaReversal-v2.994`. Explicit targets were `Growtopia.exe` (Windows x86-64, image base `0x140000000`, `/WindowsGame/Growtopia v2-994/Growtopia.exe`) and `libgrowtopia.so` (Android arm64, image base `0x00100000`, `/com.rtsoft.growtopia_2.994.apk/lib/arm64-v8a/libgrowtopia.so`). All addresses below are Ghidra static virtual addresses. Runtime addresses require module relocation.

No original client was launched, attached, or read in this pass. `read_memory` here read Ghidra's static program bytes, including zero-initialized globals; it did **not** read process memory. REA target/session ownership remains with the parent investigation. Behavioral evidence came from the existing Ghidra MCP and its advertised read-only `/get_xrefs_to` HTTP endpoint, discovered through `/mcp/schema` at the connected instance (`http://127.0.0.1:8089`).

Raw output is retained in [evidence/player-movement](evidence/player-movement/). JSON files contain Ghidra responses or address-keyed decompilation text. Five corroborated Windows matches received `Growtopia2.994-Movement` bookmarks and the Windows program was saved. No speculative types or renames were applied.

## Function map

| Role | Windows | Android arm64 | Evidence/confidence |
|---|---|---|---|
| Local arcade-input event | `140254c28` | `00a81200`, `NetControllerLocal::OnArcadeInput` | High: matching key IDs, setters, timestamps and gating |
| Local controller update | `140254e7c` | `00a81464`, `NetControllerLocal::OnUpdate` | High: matching direction handling and gravity/acceleration calls; Windows RTTI corroboration |
| Set jump key | `14024294c` | `00a9a958`, `NetAvatar::SetJumpKeyState` | High: two byte writes corresponding to held and pending states |
| Avatar frame update | `14023e024` | `00a97770`, `NetAvatar::OnUpdate` | High: jump chain, local/remote split, encoded velocity checks and sender update |
| Gravity | `1402418a4` | `00a986fc`, `NetAvatar::gravity` | High: modifiers, integration, velocity cap and encoded fields match |
| Horizontal acceleration | `140240ecc` | `00a8bacc`, `NetAvatar::ProcessAcceleration` | High: integration, sign cap, drag and environmental branches match |
| Pending jump processing | `14024bcd8` | `00a96938`, `NetAvatar::ProcessJumpKey` | High: tile IDs, grounded virtual test, eligibility and flag `0x80` |
| Jump execution | `140244ee0` | `00a96ba8`, `NetAvatar::OnJump` | High: `audio/jump.wav` xref at `140360868`, equipment IDs, impulse branches |
| Collision movement | `14025572c` | `00a9eb60`, `NetMoving::CheckMove` | High for pixel stepping and assembly callbacks; incomplete tile-rule recovery |
| Special-tile preflight | `140255f80` | `00a9e8fc`, `NetMoving::ProcessSpecialTilesWereTouching` | High for matching role/call structure |
| Tile collision candidate collection | `14029fd34` | Android named call in `CheckMove` | High for Windows implementation; exact callback semantics pending |
| Build outgoing avatar state | `1402430c0` | Named Android counterpart not separately traced | High for Windows fields/flags; complete packet enum pending |
| Apply incoming movement state | `140243228` | Android counterpart not separately traced | High for Windows fields; directly calls jump execution for bit 7 |
| Sender periodic update | `14023cab0` | `AvatarPacketSender::OnUpdate` called from Android avatar update | High for Windows 56-byte buffer and 200-tick gate |

The Windows controller RTTI chain is type descriptor `140408d40` (string at `140408d50`) -> complete-object locator `14038c188` -> pointer at `140361a30` -> vtable `140361a38`. Its second and third entries are `140254e7c` and `140254c28`. This corroborates the Android name transfer without adopting Android layout.

## Important storage detail: velocities are encoded scalars

`FUN_14023c984(float *storage, float initial)` seeds the PRNG once, gets a random float in the apparent range 3..29384, and creates a 16-byte scalar:

```cpp
storage[0] = initial + random * 0.5f;
storage[1] = 0;
storage[2] = initial + random;
storage[3] = random;
```

The effective value is `storage[0] - storage[3]*0.5f`. Writes update both `[0]` and `[2]`; consistency checks compare `[2]` against `effective + [3]` with tolerance 0.2. Reading the first float as velocity would give nonsense. New Rust gameplay can represent the recovered effective values directly; these Windows fields matter for validation and provenance.

| Windows avatar offset | Recovered interpretation | Evidence |
|---|---|---|
| `+08`, `+0c` | World position x/y, floats | Update, packet builder, collision assembly |
| `+10`, `+14` | Width/height used by collision bounds | Collision query arguments and bounds |
| `+134`, `+138` | x/y fractional movement remainder | CheckMove assembly |
| `+18c .. +198` | Encoded horizontal velocity | Acceleration, packet builder |
| `+19c .. +1a8` | Encoded vertical velocity | Gravity, jump, packet builder |
| `+184` | Grounded/standing flag, inferred semantic | Gravity zeroes positive vy; jump consumes it; packet bit 5 |
| `+1ac` | Gravity/physics processing marker | Controller clears it; gravity sets it |
| `+1ad` | Pending jump request | Jump setter and gate |
| `+1c0` | Controller object pointer | Virtual call during local update |
| `+1c8` | Packet receiver pointer; non-null takes remote branch | Update and jump execution |
| `+1d0` | Packet sender pointer | Update's sender call |
| `+1d8` | Held jump state | Setter, gravity and movement bypass branches |
| `+1dc` | Pending outgoing action flag bits | Jump, builder; builder consumes/clears it |
| `+1e0` | Movement mode/state integer | Controller/update branch gates; meaning of every mode unresolved |
| `+1e8` | Additional jump eligibility flag | Gate clears it after processing; exact source unresolved |
| `+230`, `+234` | State/modifier bitfields | Controller, gravity and collision branches |
| `+249` | Underwater state, strong semantic inference | Gravity/acceleration 0.3/underwater cap branches and Android names |
| `+250 .. +25c` | Encoded vertical acceleration/gravity strength | Gravity |
| `+260 .. +26c` | Encoded horizontal acceleration strength | Controller chooses input sign |
| `+270 .. +27c` | Encoded horizontal speed cap | Acceleration |

Offsets are Windows-specific and intentionally not inferred by adding a fixed difference to Android offsets. Width/height may differ from the narrower drawing/collision rectangle used by special-tile tests; recover collision size initialization before implementation.

## Default global constants recovered from executable initialization

The globals are zero in the static database, because executable initializer stubs populate them. The retained initializer bytes show `MOVSS XMM1,[literal]`, `LEA RCX,[scalar]`, then a tail jump to `14023c984`. Reading the literal gives the initial effective scalar value. This is initialization evidence, not evidence that equipment/configuration never changes it at runtime.

| Android supporting name / inferred Windows role | Windows scalar start | Literal address | Initial value |
|---|---|---|---:|
| `C_INTIAL_JUMP_BOOST` | `14040b818` | `140361890` | -450 |
| `C_MAX_FALLING_SPEED` | `14040b7b8` | `1403380ac` | 400 |
| `C_PLAYER_DRAG` | `14040b808` | `140352280` | 1200 |
| `C_PLAYER_FLOAT_POWER` | `14040b7c8` | `1403380f0` | 5000 |
| `C_CONTROL_MOD_WHEN_HURT` | `14040b828` | `140329468` | approximately 0.15 |
| `C_PARASOL_GRAV_REDUCE_MOD` | `14040b888` | `14032a628` | approximately 0.3 |
| `C_UNDER_WATER_GRAVITY_MOD` | `14040b898` | `14032a628` | approximately 0.3 |
| `C_MARS_GRAVITY_MOD` | `14040b8a8` | `140332e00` | 0.75 |
| `C_ONE_THOUSAND` | `14040b8b8` | `140333488` | 1000 |

Raw bytes and decoded float32 values are retained in `windows-default-constants.json`. **The player's base gravity, base acceleration, maximum run speed, and default collision dimensions have not yet been recovered from construction/configuration.** Do not substitute common private-server constants.

## Recovered normal-path pseudocode

These readable reductions preserve the basic Windows operations but omit equipment, damage, weather, water, integrity-reporting and movement-mode branches. They are specifications for the next focused pass, not complete drop-in controller code.

```cpp
float read_scalar(float *s) { return s[0] - 0.5f*s[3]; }
void write_scalar(float *s, float v) {
    s[0] = v + 0.5f*s[3];
    s[2] = v + s[3];
}

// 14024294c: two byte writes, not just a jump event
void set_jump_key(Avatar &a, bool held) {
    a.held_jump = held;        // +1d8
    a.pending_jump = held;     // +1ad
}

// 140254e7c: called from the local avatar's controller virtual update
void local_controller_update(Controller &c) {
    auto [left, right, up, down] = direction_keys();
    float accel = 0;
    if (normal_movement_mode && !movement_disabled) {
        if (left && key_not_timed_out) accel -= a.horizontal_acceleration;
        if (right && key_not_timed_out) accel += a.horizontal_acceleration;
        // Reverse-control bit +234/bit11 reverses each sign.
    }
    if (a.mode != 1) {
        a.physics_marker = false;
        gravity(a);
        process_acceleration(a, accel);
    }
    // Punching follows; pending jump is consumed later in avatar update.
}

// Normal dry, unequipped case in 1402418a4
void gravity(Avatar &a) {
    float dt = delta_tick / 1000.0f;
    if (a.grounded) {
        if (a.vy > 0) a.vy = 0;
        if (a.gravity > 0) { a.physics_marker = true; return; }
    }
    float g = a.gravity;
    if (g > 0 && a.vy < 0 && !a.held_jump)
        g += 5000; // Released-jump shortening, not a fixed jump-height formula.
    a.vy += g * dt;
    if (a.vy > 400) a.vy = 400;
    if (g < 0 && a.vy < -400) a.vy = -400;
    a.physics_marker = true;
}

// Normal case in 140240ecc
void process_acceleration(Avatar &a, float accel) {
    float dt = delta_tick / 1000.0f;
    if (accel > 0 && a.vx < a.max_speed)
        a.vx = min(a.vx + accel*dt, a.max_speed);
    else if (accel < 0 && a.vx > -a.max_speed)
        a.vx = max(a.vx + accel*dt, -a.max_speed);
    else
        accel = 0;
    if (accel == 0 && !damage_control_flags)
        a.vx = approach(a.vx, 0, 1200*dt);
}
```

`approach` is corroborated by Windows `14008e514`, which moves toward a target by the supplied step and clamps overshoot. The exact control-modifier gates and cap-boundary case must follow the raw routine when expanded: for example, acceleration becomes zero when already at the corresponding speed cap, which can enable drag in the same update.

Jump processing (`14024bcd8`) first requires `pending_jump`. It checks a grounded virtual method, extra eligibility at `+1e8`, `+284`, state bit 0, descending velocity / `+162f`, underwater state, center tile `0x1a5c` / `0x1f10`, and active gravity-jammer flag. An accepted local jump calls `140244ee0` and ORs `0x80` into pending packet flags. Both pending and `+1e8` are cleared on exit, including rejected requests.

Jump execution's normal accepted impulse is **-450**, stored through the encoded vertical velocity. Underwater/particular floor tiles/modifier state use `-450*0.6 = -270`. There are additional eligibility gates and equipment-specific audio/double-jump flags; Android named functions help distinguish these. It is unsafe to reduce the whole jump rule to `grounded => vy=-450` yet.

Avatar update (`14023e024`) runs the local controller, gathers special-tile contacts, processes tile effects and the pending jump, then runs movement collision and later packet sending. `dt` is derived from `GetDeltaTick / encoded(1000)`. It has a separate remote receiver/interpolation path and several non-normal movement states. Exact special-tile displacement clamps require an assembly follow-up; Android's apparent x [-32,32], y [-32,1] preflight should not be copied without that Windows check.

## Collision: assembly is essential here

Windows `14025572c`'s decompiler reports numerous removed-unreachable-block warnings and **omits the collision-candidate vector and callback handling**. Its raw pseudocode alone would falsely suggest movement only checks world bounds. The assembly retains the missing logic:

- Add each axis displacement to its remainder (`+134` / `+138`), then use Windows `floorf(sum+0.5)` and retain the fractional difference.
- Process x first, then y, in one-pixel increments of sign ±1.
- Reject world bounds using map dimensions multiplied by 32 and avatar width/height.
- Query `14029fd34` with the candidate rectangle, movement filter and axis direction.
- For each candidate tile, invoke avatar virtual callback slot **+0x50** for x (`140255959`) or **+0x58** for y (`140255b62`). A true return stops that axis and sets the corresponding caller-provided collision boolean (`1402559d4` / `140255bd8`). Otherwise advance the position by that pixel.

Android uses an integer cast in its decompilation where Windows explicitly calls `floorf`, and different vtable slots. This is a concrete reason to verify platform correspondence rather than copy Android output.

`14029fd34` collects nearby tiles, filters collision eligibility, handles direction-sensitive collision type 5 and tile flag bit 5, and performs strict rectangle overlap against 32-pixel tiles. The avatar callbacks, tile collision classification, standing state transitions and velocity cancellation still need independent recovery. Current collision assembly is retained as `windows-checkmove-assembly.json`; do not “fix” the misleading decompiler by deleting original branches.

## Outgoing and incoming movement boundary

Windows `1402430c0` constructs state in the 56-byte update payload:

| Payload offset | Content confirmed in this routine |
|---|---|
| `+0c` | Flags: facing `0x10`, standing `0x20`, `+185` -> `0x20000`, plus accumulated action flags |
| `+14` | Avatar `+224` action data |
| `+18`, `+1c` | Position x/y, `floorf(position+0.5)` |
| `+20`, `+24` | Decoded velocity x/y |
| `+2c`, `+30` | Avatar `+178`, `+17c` tile/action coordinates |

It clears pending flags/action data and resets coordinates to -1 after construction. Sender `14023cab0` zeroes 0x38 bytes, writes payload type byte 0, builds state, and calls send wrapper `14028569c` with outer message kind 4 and size 0x38. It ordinarily gates updates on a tick deadline incremented by **200**, with flags/forced-update paths resetting the gate, and compares the new payload with the previous 56 bytes to suppress unchanged repetition. This does **not** establish a universal 5-Hz update rate: clock semantics and immediate-update branches need runtime validation.

Incoming routine `140243228` reads flags at +0c, position at +18/+1c and velocities at +20/+24. It applies either displacement toward received position or direct position depending on a flag, restores local state bits, and invokes jump execution when bit 7 is present. This proves networking touches visual/action state as well as coordinates; it does not recover the full server-correction policy.

## Remaining work and runtime validation plan

Static analysis is sufficient to start an implementation from these routines, but claiming native controller parity requires traces. The unresolved high-impact issues are base player configuration, complete collision callbacks/one-way tiles, jump eligibility and repeat-input semantics, timing/order under different frame rates, remote interpolation, server corrections and equipment modifiers. No known essential static-analysis blocker occurred in this pass.

Use only `patched/Growtopia-v2.994-debuggable/Growtopia.debuggable.exe`, at most one reference instance. The user-provided `GrowtopiaServer/server` is the controlled login/world-entry/block-breaking test harness; server source does not define client physics. A minimal compatible world fixture should include a level floor, wall, ceiling and one-way platform. Test unequipped walking, release-to-stop, simultaneous left/right, held versus tapped jump, ceiling collision, ledge departure and landing before exotic tiles.

Record at these relocated Windows addresses:

1. `140254e7c`: RCX is the controller; `[RCX+8]` is its avatar. Capture actual input state and delta tick, both before and after its gravity/acceleration calls.
2. `1402418a4` / `140240ecc`: RCX is avatar. Read position, encoded vx/vy including all four floats, per-player acceleration/gravity/speed scalars, held/pending/grounded bytes and state bits. For acceleration the second float argument is XMM1 under Windows x64 calling convention.
3. `14024bcd8` / `140244ee0`: log accepted/rejected jump requests, tile IDs, decoded vy before/after, and pending flags. Validate the proposed -450/-270 impulses and held-jump shortening.
4. `14025572c`: RCX avatar, XMM1/x displacement, XMM2/y displacement, R9D collision filter, stack output pointers. Break/trace virtual call sites `140255959` and `140255b62` to identify actual callback targets and resulting grounded/velocity writes.
5. `1402430c0` and `140243228`: retain sanitized 56-byte state records, local trajectory and incoming position changes. Distinguish local integration from server corrections.
6. `14023cab0`: record actual send timestamps under 30/60/120 Hz and when jumping/landing. Avoid using blocking breakpoints to judge timing.

A compatible controlled server or replayed world fixture isolates these cases. A running client at the title screen alone cannot validate movement. Debugger/watchpoint support is useful but a particular Cheat Engine MCP is not mandatory: any available debugger/tracer able to capture these fields and code sites can establish the missing evidence.
