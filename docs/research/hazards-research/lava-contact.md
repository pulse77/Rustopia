# Windows 2.994 lava/contact recovery

Static Ghidra investigation, 2026-10-11, project `GrowtopiaReversal-v2.994`. All Windows calls explicitly targeted `/WindowsGame/gameFiles/Growtopia v2-994/Growtopia.exe`; metadata confirms supplied EXE, x86:LE:64, base140000000. Android named functions supplied discovery and corroboration only. No original client launch, debugger attachment, or live comparison in this pass.

## Confirmed contact path

`140255f80` performs contact preflight separately from final geometric collision. It rounds predicted displacement plus the existing fractional remainder with floor(value+0.5), queries overlapping tiles horizontally at `(x+dx,y)`, then vertically at `(x,y+dy)`. It stops each callback iteration when the virtual callback returns false. If rounded dy is zero and supported is true, dy becomes1. The caller clamps predicted displacement x[-32,32],y[-32,1], as recovered previously in `docs/research/avatar-parity-research/controller-physics.md`.

`14029ff40` accepts every nonzero effective foreground item (and foreground0 with tileflag12), then requires strict overlap with a full32x32 tile rectangle. A merely touching edge does not count. Contact callbacks dispatch category/flag effects before ordinary permission/geometric blocking.

Horizontal `140243f2c` and vertical `1402442fc`: avatar state bit0 bypasses these tile effects; bit10 suppresses lethal effects; bit9 suppresses hurt effects. Category6 is lethal. Category0x10 is fire/burn hurt; category0x19 is ordinary hurt. Tileflag12 is fire hurt. Categories0x7e/0x46 are hurt only with tileflag6 enabled. Category0x2d or item-record flag15 can be lethal with tileflag6 enabled. Equipment/permission special cases remain outside this slice.

## Confirmed responses

Vertical `14024465c`: positive gravity assigns vy=-800 if descending/stationary and negates negative vy if rising; nonpositive gravity assigns vy=-50. Clears supported, sets hurt-control+1d9. Horizontal vx keeps current sign and minimum magnitude300; exactly zero vx chooses sign from facing. Horizontal `1402447dc`: negate vx, then enforce minimum magnitude300 only if hurt-control+1d9 is clear. Horizontal contact does not independently add a vertical impulse or set hurt-control. Landing clears hurt-control. Gravity/control use the previously recovered0.15 hurt modifier.

Fire helper `140244e04` calls positioned `audio/burn.wav`, ORs outgoing local movement bit0x40, and calls render damage subtype0. Ordinary helper `140244e70` uses `audio/ouch.wav`, movement bit0x10000, render subtype1. Both only set outgoing bits for local avatars (receiver pointer+1c8 null). Render `1400b6114` clears its action-time accumulator, sets action3/subtype, and sets a400ms color0x8080ffff through `1400b6204`; ordinary subtype additionally emits particles. Hurt visual is skipped if render action is6.

There is no universal hurt cooldown, hit counter, or health subtraction in the recovered contact/response/fire/ordinary helpers. Do not invent a three-hit local lava death rule. `1402470e0` time gate belongs to low-speed stuck/support reporting: support categories6 and0x10/0x19/flag12 increment separate counters, reporting after >20 and >25 respectively while |vx|<140 and |vy|<200. Its packet helper `1401aa9f8` sends type4/subtype0x19, extra discriminator3 or4 and the counter. This is not a bounce immunity timer.

## Confirmed immediate death request

`140247398` ignores the request if avatar+1e0 is already nonzero, sets state2, calls `140245554` (registered OnKilled), then sends type2 text `action|respawn_spike\n`, adding tileX/tileY for an actual tile. `140245554` clears local support counters, resets movement modifier values, marks outgoing movement bits0x904 and forces sender notification, plays positioned `audio/male_scream.wav` when its auxiliary render pointer is null, and starts the death render routine. It does not immediately teleport the local actor to a guessed spawn. Server confirmation/respawn scheduling must be handled separately.

## Evidence and limits

Raw results: `evidence/windows-lava-contact.json`, `windows-hurt-effects.json`, `windows-hurt-dispatch.json`, `windows-contact-preflight.json`, `windows-overlap-query.json`, `windows-target.json`. Android `NetAvatar::HandleTileDamageHorizontally/Vertically` at00a9b904/00a9bd80 and `NetAvatar::OnFireDamage/OnDamage` at00a9a190/00a9a2dc match the Windows branch structure/constants/sound/packet bits; retained in `android-hurt-discovery.json` and `android-hurt-effects.json`.

Unknown: official server policy for repeated lava hurt (the client reports burn), full equipment and tile permissions matrix, exact remaining hurt animation/action timing and particles, and reference runtime comparison. The retained code establishes the ordinary unequipped contact mechanics statically, not runtime parity.

## Death lifecycle follow-up

Item category references above refer to recovered ItemInfo+4, the `action` field in the reconstruction. They do not refer to `collision_type` at ItemInfo+0x6c. This distinction matters for Lava action16 versus deadly action6; a geometric collision code6 is not independently proven to be a lethal trigger by these helpers.

`14023e024` has no timer-based local death-state reset. State1 skips support/sweep; state2 still permits those branches, but special contacts and pending jump/center interactions require state0. `140243b90` OnSetPos resets position, stored vx/vy, surface/hurt-control and sender state, but does not write avatar+1e0. `14024704c` OnSetFreezeState writes+1e0 from its argument. Its2→0 transition invokes `14024c830` OnRespawned. Thus a position correction alone does not unfreeze the actor; the client awaits the appropriate server freeze/callback lifecycle rather than inventing a local spawn timer.

OnRespawned `14024c830` ORs local movement0x2800 and forces a sender update, invokes a special tile respawn effect helper, and calls renderer reset `1400b78a4`. Reset returns renderer action0, clears rotations/limb offsets, sets x/y scale to0.01 for the reappearance transition, not full scale immediately.

Remote packet receiver `14023c1b0` interpolates and calls `140243228`. Effect consumption: packet flag0x40 invokes fire,0x10000 invokes ordinary damage;0x100 directly positions the remote actor using original packet x/y then invokes OnKilled;0x2000 invokes OnRespawned.0x800 is not itself the death/respawn callback bit. Local OnKilled's0x904 combines death0x100, snap0x4, and another flag0x800; OnRespawned's0x2800 combines respawn0x2000 with0x800. The movement builder `1402430c0` copies these one-shot event flags then clears them.

Animation update `1400aada0` action6 calls death dispatcher `1400d5874`; ordinary mode uses `1400c09a8`, matched to Android named `AvatarRenderData::UpdateDead`00ac3b20. Ordinary UpdateDead sets pose5, accumulates elapsed seconds, rotates opposite limb angles at±720deg/s, resets offset targets0, zeros scale after elapsed>1s, and returns renderer action to0 after elapsed>2.5s. This visual timer does not write NetAvatar death-state+1e0, invoke OnRespawned, or relocate the avatar. Specialized death modes have separate update routines and remain unimplemented unless individually verified.

Follow-up evidence: `windows-avatar-main-update.json`, `windows-freeze-position-packet-state.json`, `windows-on-respawned.json`, `windows-movement-receiver.json`, `windows-movement-effects-and-dead-dispatch.json`, `windows-update-dead.json`, `windows-death-respawn-render.json`, `android-update-dead.json`.
