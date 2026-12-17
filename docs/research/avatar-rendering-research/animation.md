# Windows avatar animation recovery

Chat emotes were later measured in the running client and implemented; [emotes.md](../emotes.md) supersedes the emote notes below.

Research date: 2026-10-10. **Static Windows findings**, plus tests of the reconstructed animation module. No original client, server or debugger was launched by this worker. Direct original-client measurements and recordings remain deferred at the user's request.

The incomplete Rust avatar's walking atlas-frame counter is not the recovered ordinary animation mechanism. Windows keeps two scalar limb displacement values, two targets, two angles, a pose selector and state/step flags. Rendering consumes those independently; sprite selection alone cannot restore limbs.

## Provenance and evidence

AGENTS.md, reverse-engineer-anything SKILL.md, existing [avatar-state research](../avatar-parity-research/avatar-state.md) and retained windows-animation-common/windows-render-reset evidence were read first. The connected Ghidra instance was confirmed as **GrowtopiaReversal-v2.994**, program **/WindowsGame/gameFiles/Growtopia v2-994/Growtopia.exe**. Every new analysis call names that program explicitly. [program.json](animation/program.json) confirms x86:LE:64:default, Windows compiler, image base 140000000 and supplied executable path. All addresses here are static VAs.

Fresh raw responses and expanded pseudocode are in [animation/](animation). Common idle/walk/air pseudocode files are expanded from unchanged existing `docs/evidence/avatar-parity-research/avatar/windows-animation-common.json`; they are reuse, not a new analysis claim. The reset evidence remains in the previous research folder. New helper/update/enter-walk pseudocode is retained in windows-new.json; special handlers, action initializers and emote handlers each retain raw JSON and expanded .c files. Android function-name search was exploratory only; no Android layout or implementation was transferred.

| Role | Windows VA | Evidence |
|---|---|---|
| Reset | 1400a8798 | prior windows-render-reset.json |
| Frame animation update | 1400aada0 | animation/1400aada0.c, windows-new.json |
| Linear approach | 14008e514 | animation/14008e514.c |
| Degree approach | 14008bba4 | animation/14008bba4.c and angular-assembly.json |
| Idle | 1400bf0d4 | animation/1400bf0d4.c, reused common evidence |
| Walk | 1400bfff0 | animation/1400bfff0.c, reused common evidence |
| Air | 1400bf68c | animation/1400bf68c.c, reused common evidence |
| Enter walk | 1400c4fb4 | animation/1400c4fb4.c |
| Sliding/rotation branch | 1400c0770 | animation/1400c0770.c |
| Swimming | 1400bec2c | animation/1400bec2c.c |
| Modifier bit16 arm pose | 1400c5040 | animation/1400c5040.c |
| Equipment vertical offset | 1400ac9f4 | animation/1400ac9f4.c |
| OnAction command handler | 14024fde8 | animation/14024fde8.c |
| Action initializers | 1400b8134..1400b89b8 | action-initializers.json |
| Emote handlers | table below | emote-handlers.json, expanded .c files |

The constants and branch order below are confirmed static. Names such as displacement, arm, persistent step and sliding describe uses and remain semantic interpretations until native rendering/runtime corroborates them. Obfuscation-counter globals DAT_14040a870/874/878 were retained in raw evidence; they must not be promoted to animation state.

## State slice and reset

Let R be embedded render state at avatar+3c8, as recovered previously:

| Offset | Use |
|---|---|
| +1238 / +123c | velocity x/y after avatar-state copy |
| +125f | grounded |
| +1260 | rotation/sliding branch selector, exact producer semantics pending |
| +1261 | underwater |
| +1263 | falling-angle exception enable, producer semantics pending |
| +1265 | facing |
| +1294 | animation state byte |
| +129c | state timer/progress, interpretation varies by state |
| +12a8 | persistent step flag |
| +12b4 / +12bc | paired scalar displacement values A/B |
| +12b8 / +12c0 | paired displacement targets A/B |
| +12c4 / +12c8 | paired degree angles |
| +12d0 | pose selector consumed by renderer |
| +12d1 / +12d2 | state-specific phase/subphase bytes |
| +1314 | frame seconds |
| +132c / +1330 | current visual x/y scale |
| +1334 / +1338 | target visual x/y scale |
| +135c | walk cadence denominator, reset400 |

Reset zeroes state, displacements, targets, angles, pose selector and persistent step flag. Visual scales/targets are1.0. Cadence denominator is400.0. Reset excerpt does **not** establish a general initialization value for +12d1; entry routines assign it before ordinary walk uses it. The standalone rewrite defaults that private field tofalse, which cannot affect the supported ordinary path before enter-walk overwrites it.

## Exact common helpers

14008e514 is a clamped linear approach: move toward target by the supplied amount; clamp to target if crossing it. It is not exponential interpolation.

14008bba4 computes raw `abs(target-current)` and step `min(raw_difference, limit)`. If difference is below180, it moves numerically toward target. At difference **>=180**, it goes the opposite direction: current<=target subtracts step and adds360 once if negative; current>target adds step and repeatedly subtracts360 while>=360. The assembly confirms MINSS before the180 comparison and opposite-direction branch. This should not be silently replaced by a conventional shortest-arc lerp: the step clamp uses the **raw**, not wrapped, difference. Very large timestep steps can therefore differ.

## One ordinary animation update

NetAvatar OnUpdate's recovered tail first copies post-movement avatar state with1400a9a98, then calls1400aada0; packet sending follows. The animation routine obtains GetDeltaTick milliseconds / decoded1000 and writes R+1314. This native value is distinct from any rewrite timestep cap.

Before state dispatch, it updates visual scale toward clamped targets ([0.01,2]) ordinarily at2*dt, clears/rebuilds transient draw offsets, updates equipment objects and timers, and clamps displacements to[-2,+1]. The ordinary state handler then executes. After dispatch there are underwater-selector overrides, timer/effect updates and equipment exceptions. Only the dry unequipped ordinary paths below are implemented by the new standalone module. Reset/update effects and equipment cannot be claimed implemented by that module.

The native handlers recursively call the next handler immediately on transitions; there is no compulsory one-frame idle/walk/air delay.

### Idle0

If not grounded, setstate2 and immediately run air. Otherwise, nonzero vx enterswalk and immediately runswalk unless one of the recorded equipment exclusions suppresses that transition.

For ordinary idle, approach A/B toward their **previous** targets by20*dt, then assign both targets0 and pose selector0. Ease both angles toward0. If either raw angle is outside[-20,20], use900*dt for both; otherwise100*dt. Thus release/landing can keep the old displacement target for the first idle frame. A normalized angle such as350 takes the fast branch even though it represents-10 degrees.

### Enter walk1

1400c4fb4 setsstate1. If persistent step isfalse, phase=1 and targets/current=(0,-2). If persistent step istrue, phase=0 and targets/current=(-2,0). Toggle persistent step afterwards. This initialization is distinct from walking updates and persists across stops.

### Walk1

Airborne transitions directly toair. vx==0 transitions directly toidle. Otherwise, if R+1260 is nonzero the special rotational branch1400c0770 takes over.

Ordinary displacement amount is `abs(vx)*dt*20/400`, using the reset denominator. Some equipment halves it. First approach both previous targets. Then set selector0 and reverse the pair when the designated descending side reaches its target:

- phase0: if A<=targetA, phase=1, persistentstep=1, clampA to oldtargetA and set targets=(+1,-2).
- phase1: if B<=targetB, phase=0, persistentstep=0, clampB to oldtargetB and set targets=(-2,+1).

For ordinary unequipped arms, angleA approaches `(A+1)*20` and angleB approaches `(B+1)*20`, each adding360 once if targetnegative, at900*dt.

Do not replace this with a sinusoid or fixed four-frame walk loop. Despite target+1, an uninterrupted bout starting from(0,-2) ordinarily reverses when the descending limb reaches-2 while its partner has only risen to0. The target+1 need not be reached; initial state, interruption and frame quantization affect the observed endpoints. This follows the recovered branch order, rather than an invented full-range oscillator.

### Air2

If grounded, setstate0 and immediately executeidle (which may enterwalk in the same frame). If underwater, setstate14 and execute swimming.

For dry air, first approach A/B toward **previous** targets by30*dt. Then:

| Vertical velocity | Selector | New displacement targets | Ordinary angle target | Angular rate |
|---|---:|---|---:|---:|
| vy<0 rising | 1 | (+1,+1) | (200,200) | 900*dt |
| vy>=0 falling/apex | 2 | (-2,-2) | (330,330) | 200*dt |

Zero vertical velocity is the falling/apex branch, rather than the rising branch. Equipment, +1263 and active effect+16bc can change targets/angles/selector; those exceptions remain explicit gaps. In particular+16bc assigns selector3 and targets angles115/245 during falling.

### Swimming14 and rotation/modifier branches

Swimming is a separate state, not ordinary air with a different body frame. It uses vector-speed magnitude for cadence, paired target alternation and selector28 (or8/0 equipment branches), with ordinary angular rotation and180-degree pair separation. 1400c0770 zeros paired targets, approaches them30*dt, setsselector2 and rotates angles in opposite directions based on horizontal speed. Modifier bit16 uses arm targets270-A*10 and280-B*10 at300*dt; bit17 can directly spin the pair. These are traced static branches, not yet implemented in the ordinary module.

## Network actions and special-state coverage

14024fde8's direct command comparisons and initializer writes establish these names on Windows:

| Command | State | Initializer | Update handler |
|---|---:|---|---|
| /wave | 7 | 1400b8134 | 1400c0fd4 |
| /dance | 8 | 1400b8174 | 1400c10f0 |
| /sleep | 9 | 1400b82a4 | 1400c2bf0 |
| /yes | 10 | 1400b835c | 1400c2e54 (not expanded this pass) |
| /no | 11 | 1400b83a4 | 1400c3588 |
| /cheer | 12 | 1400b8224 | 1400c2628 |
| /shower | 13 | 1400b8254 | 1400c285c |
| /fp | 15 | 1400b83d4 | 1400c3724 |
| /omg | 16 | 1400b8778 | 1400c3a44 |
| /idk | 18 | 1400b87b0 | 1400c3084 |
| /rolleyes | 21 | 1400b8968 | 1400c45d8 |
| /furious | 22 | 1400b89b8 | 1400c4748 |
| /fold | 24 | 1400b8804 | 1400c329c |
| /dab | 25 | 1400b81dc | 1400d5f8c |

Data-byte reads establish /dab,/omg,/yes,/idk from140360e90+, /no at1403609c4 and/fp at140360a5c. /love,/lol,/troll instead set avatar+1b4 timed overlay states14/8/15 and avatar+1b8=3seconds; body-state mapping must not be assumed for those.

Examples of recovered differences useful for later parity:

- Wave lasts up to2seconds, selector8; angleA approaches0 at180*dt while B alternates225/135 at720*dt.
- Ordinary dance usesselector8, mirrored arm targets among135/225/315/45, speed560*dt or1000*dt, pair displacements together at10*dt, and a four-phase one-second cycle. Movement magnitude above10 switches toenterwalk. Equipment dispatches entirely different dance handlers.
- Sleep uses slowly approaching displacement targets(-1,-1), angle0 at100*dt, selector18/19 toggled eachsecond and a timed particle.
- Cheer alternates180/330 arms at860*dt with displacement targets4/-1; common pre-dispatch clamp can affect the+4 target. Usually ends after3seconds when arms return, with a4second ceiling.
- Shower uses selectors18/19, angle135/225 andmirrored partner at420*dt, pair targets+1 at20*dt, and multiple timed effects; ends after21 halfpose switches.
- Fold uses selector17, deliberate rotation direction toward100/275 rather than the shared angle helper, plus transient offsets; release starts after9seconds and ends by10.
- Dab has state-specific selector8/17, rotationtargets0/100 and0/135, paired movement and a four-phase one-second cycle, plus equipment-aware helper/effects.

These findings give semantic state identities and partial behavior; they do **not** recover the complete rendered/effect result. Main rendering research owns exact atlas geometry, anchors, stacking, tint and transform consumers.

## Implementation and tests

[avatar_animation.rs](../../../client/src/avatar_animation.rs) implements the dry unequipped idle/walk/air branch with explicit state, paired values, prior targets, persistent phase and degree helper. update takes grounded,vx,vy,dt seconds; no animation-specific timestep cap is introduced. It is independent of Bevy APIs and leaves collision/controller timing to the caller.

Two standalone Rust sequence tests passed: rising→apex→falling→landing→settledidle (including first-frame old-target behavior), and opposed walking limbs/speed-dependent cadence for left/right plus moving landing. These are reconstruction tests only, not original-runtime comparison.

## Remaining parity gates

- Match each scalar/angle/selector to exact native draw transforms and atlas cells; this report does not invent limb origins.
- Trace all equipment predicates and cadence denominator overrides before equipped-animation parity.
- Recover producer semantics for1260,1263,1267 and active temporary effect16bc.
- Complete state3/4/5/6/17/19/20/23 triggers and render/effect behavior, plus the equipment subhandlers. The emote handlers are done; [emotes.md](../emotes.md#known-gaps) lists what is left.
- Trace packet sender/receiver action bits, local input and OnAction dispatch into appropriate state entry rather than merely rendering a pose.
- Blink, expression and emote particles are done. Recover the remaining transient scale/offset together with body animation; their timers are not interchangeable.
- Later native recordings: matched dt/speed walking start-stop and reversal, rising/apex/falling/landing (idle andmoving), zero-velocity remote packets, correction duringmotion, both facings, swimming/sliding/modifier bits, each emote interruption, and representative equipped variants. Retain frame field snapshots alongside images; decompilation alone does not establish full avatar parity.
