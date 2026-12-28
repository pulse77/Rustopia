# Other players in a world

Implemented and checked 2026-10-10 in the existing Rust client.

The client accepts global `OnSpawn` records for existing players and later arrivals,
keeps avatars indexed by netID, interpolates their subtype-0 movement, draws their
ordinary animated avatar and name, and removes them on `OnRemove`. Remote spawns
do not change the controlled player, camera target, inventory or outgoing movement
sender. Those foundations already existed; this pass adds addressed name/visibility
updates and closes correction and callback lifetime gaps.

## Changes

- Targeted `OnNameChanged` updates the displayed name, preserving inline color codes.
- Targeted `OnInvis` changes visibility using the existing renderer policy (invisible
  remote actors and their shadows/name labels are hidden; the local actor stays visible).
- `OnSetPos` discards this reconstruction's previous interpolation sample so it cannot
  pull a corrected remote avatar back to the old location on the next frame.
- Removal discards pending targeted callbacks. A replacement spawn also discards
  callbacks queued for the prior actor with that ID, including a displaced local actor.
  Callbacks queued after the new spawn still work. This is an ownership policy of the
  rewrite, preventing reused IDs from inheriting stale corrections/appearance changes.
- Malformed `OnSpawn` callback argument types now fail explicitly.

## Compared with 5.63 (2026-12-28)

See "The other player" in `tools/parity-563/README.md` for the recordings, results and gaps.
`AvatarRenderData::maxSpeedX` stays 400 for other players; `UpdateOnIce` (5.63 1403e7010) is the
sliding pose, shown while movement flag 0x20000 is set.

## Windows provenance and limits

Ghidra confirmed the authoritative target `/WindowsGame/gameFiles/Growtopia v2-994/Growtopia.exe`
at image base `140000000`. Retained static responses
contain `14024c878` (name change), `140251398` (invisibility byte at avatar+0x220),
`140243b90` (position correction), and `14023c47c` (remote packet receipt). A focused
follow-up also verified the name-copy helper `1401b59a8`. Name/visibility bookmarks
were saved in the existing analyzed Windows program. The name handler's country/legend
suffix effects remain unreconstructed. Accepting both signed and unsigned visibility
variants is a rewrite compatibility policy; the native getter is unsigned.

Correction writes and zero velocities are confirmed Windows behavior. Clearing our
pending presentation sample is a rewrite policy; native correction does not visibly
clear the receiver in this handler. It is not a claim about native receiver lifecycle.
The existing [avatar research](avatar-parity-research/avatar-state.md) and
[integration research](avatar-parity-research/camera-integration.md) retain spawn,
removal, interpolation and callback dispatch provenance. Native packet age, remote
collision filtering, special action replay, equipment effects and privilege visibility
remain incomplete. No original client, server or debugger was launched in this pass.
Remote players now play [emotes](emotes.md), but only the local avatar's were compared with native.

## Verification

`cargo test --locked`: 77 tests passed, including four new multiplayer packet fixtures
in `client/src/network/player_tests.rs`. Fixtures encode actual application
envelopes and VariantLists and run the normal `Session::receive`, player stepping
and renderer paths. They cover existing remote players arriving before local spawn,
multiple independent actors, interpolation, warp, facing/grounded/animation state,
ignored local/unknown-ID movement, a sole local sender, targeted corrections/name/
visibility, removal, replacement, netID reuse and world-exit cleanup.

The original-asset render test compares pixels before join, after join, hidden,
visible again and after removal, and checks the local camera does not move. Its
generated capture is `client/target/remote-player-join.png` (excluded from
published source). It passed with supplied assets available and the two-avatar
capture was visually inspected. These are reconstruction fixture checks, not
measured original-client parity or an ENet multiplayer acceptance run.

## Supplied server boundary

The following was the boundary of the client-only pass. The user subsequently
authorized server multiplayer support; [live multiplayer](multiplayer-milestone.md)
records the implemented broadcasts and focused three-client smoke test.

The supplied fixture `GrowtopiaServer/server/session.hpp::join_test` currently
sends only the entering player's spawn. Its subtype-0 handler ignores movement
with the explicit comment that there are no other avatars in this milestone.
It does not exchange current-world player spawns, broadcast join/remove, or relay
remote movement. Consequently two clients connected to that fixture will still
not see each other until a compatible server supplies those messages. The server
source/data were preserved; implementing a server remains outside this client task.
