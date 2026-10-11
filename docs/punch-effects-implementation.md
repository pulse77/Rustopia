# Ordinary punch and build feedback

Particle lifecycle/rendering was corrected after the user's visual rejection: [follow-up evidence and correction](punch-particle-correction/README.md). The puff now advances through native atlas columns0..8 and rotates +360 degrees/second; the initial static-frame/-720 interpretation was wrong. Historical first-pass validation below did not establish particle visual parity.

Implemented 2026-10-11 in the existing Rust client, using Windows 2.994 as the behavior authority. Particle evidence and raw analysis are retained in [punch-effects-research](punch-effects-research/README.md).

## Hand animation

`avatar_animation.rs` retains an independent hand action with target, elapsed time, extension/retraction phase and XY scale. `avatar_render.rs` loads the original `game/player_puncharm.rttex`, uses its 20x48 cell 9 for the skin-colored rear arm, and preserves the ordinary front arm. Windows `1400e4a9c` supplies the rear shoulder anchor `(center+8-16*facing,bottom-14)`, alignment 5, pivot `(0,1)`, direct angle and action scales. Its item-zero helper `14027d6ac` returns 1, suppressing the additional equipment-colored arm overlay. Existing silhouette rendering uses the same hand pose.

OnPunch `1400ad098` sets state 4, clears phase/time, stores the target tile center, and turns facing toward it. UpdatePunch `1400b9764` ordinary path aims from `(center+7-14*facing,bottom-14)`, assigns expression 4, approaches the other arm toward 20 degrees at 900 degrees/second, and approaches leg offsets to zero. For the first 0.2 seconds, scales are `1.5*t/0.2` and `distance/48*t/0.2`, clamped to at least 0.01. Then the native scalar approach retracts toward width 0.3 and length 10/48, with rates derived from the current length/width ratio and 100*dt. The reconstruction ports this extension/retraction and its ordinary expression.

UpdateBuild `1400bfb88` uses state 5, aims toward a randomly jittered point within +/-16 px of tile center, sets width 1 and length distance/48, selects expression 1/2 based on target height, and clears after >0.5 seconds. Native build also randomizes both leg-offset targets in [-2,1] and approaches them at 100*dt, while settling the other arm toward zero at 300 degrees/second. These details are implemented. Windows assembly (`windows-UpdateBuild-assembly.json`) and literal bytes corroborate the arguments missing from decompilation: `14032b214=00009643` (300), `14032fd48=0000c842` (100), `1403229a4=000000c0` (-2), `140322900=0000803f` (1). Hand actions dispatch their own pose update while the physics controller continues moving. Locomotion presentation resumes after the hand ends. The RNG sequence remains a reconstruction choice.

## Integration

Seed placement was traced separately after this milestone: action19 bypasses
the extended hand and launches a flying seed sprite. Movement packets now
carry the placed item ID at header+20, allowing the same distinction for
remote players. See [the native seed trace](seed-placement-animation/README.md).
The ordinary block attempt behavior below does not apply to seeds.

`Session::edit_tile` starts the local pose after checking the selected item and reach. A reachable occupied placement attempt also animates without sending a tile edit. This attempt presentation is a reconstruction policy pending a matched native occupied-tile observation. It shares the existing 200ms use cooldown. No map or inventory edits are predicted.

Movement sends the hand target in packet offsets +44/+48 and flags 0xa00 for punch or 0xc00 for build. Remote subtype-0 packets start corresponding poses only for existing live remote actors with valid world coordinates. Local echoes do not restart the pose. Death clears it; world transitions replace the actor/effect container. Facing in the outgoing edit request follows the selected target.

`interaction_effects.rs` implements the recovered type-1 puff. Build emits scale 1 at the jittered point every 50ms; successful ordinary authoritative damage and final destruction emit scale 2 at tile center when the actor exists. Final destruction checks the pre-update tile before producing its puff. Effects draw above the world/avatar passes from the original particle atlas, follow camera projection/zoom, expire at 0.5 seconds, and use bounded storage. See the particle report for special-item exclusions and pool/RNG differences.

## Reference runtime observation

The user supplied two native screenshots during this pass. The build image shows the long hand aimed upward, an open-mouth expression and clustered puffs around the target; the punch image shows a shorter thick arm aimed upward-left, the punch expression, silhouette and larger overlapping puffs. They corroborate the recovered pose/atlas choice and particle clustering, but do not measure animation timing. Copies are retained separately at `title-client/validation/punch-reference-images/native-build.png` and `native-punch.png`; originals were unchanged.

Only `patched/Growtopia-v2.994-debuggable/Growtopia.debuggable.exe` was launched. The user handled login. The existing compiled private-server fixture was started with loopback discovery on TCP80 and ENet on UDP17091; its working directory/logs are separately under `title-client/validation/punch-reference-server`. Other already-running fixture listeners were left alone. Original executables/assets/data were not edited.

Selected-window observations showed world entry, the user's placed platform, an additional placement and a punch that produced block cracks. Corresponding logs establish successful native placement and damage. Native movement flags were 3104 (`0xc20`, build plus grounded) and 2592 (`0xa20`, punch plus grounded). These are runtime packet observations, not frame-by-frame animation measurements. The API snapshots occurred after the short hand transients, so their exact visual timing and native/reconstructed frame alignment remain unverified. Computer Use was stopped by a physical Escape key and no further app input was sent until the user's explicit "continue". The resumed UI action only focused the reconstructed client for its automated smoke check. No debugger attachment or live-memory inspection occurred.

## Validation

The 97-test suite passed, including new extension/retraction/build-expiry and death cleanup, local animation without predicted world/inventory changes, remote action dispatch, particle lifetime/capacity/random ranges, and rendering with supplied original assets in both directions and at different heights. Generated pose sheet: `title-client/validation/avatar-atlas/reconstructed-hands.png` (reconstruction-only image). Compilation, tests and fixture interoperability do not establish complete native animation parity.

The optimized standalone package was rebuilt. `scripts/world-smoke.ps1 -InteractionProbe -ClientExecutable ./dist/growtopia-rs.exe` passed against a separately copied listener: TEST loading, authoritative damage6/damage12/final break, movement/pickup, item selection and placement. Outputs are in `title-client/validation/world-9816acadb62e4225a071816abb1cd0cb`. No supplied listener executable/data were changed. A Bevy window smoke reached world entry and HUD/options return, then failed its pre-interaction held-key movement assertion (`runtime.rs:1768`); focus/input interference with the user-controlled reference window is a possible cause, not established by the log. Its result does not validate the subsequent GUI interaction stages. Logs: `title-client/validation/network-bb2ff19cd419418b83446e98a3f72a36`.

After the user's screenshots/continue instruction, the final package passed the isolated headless interaction check again (`validation/world-30d2dcdc7f6b4b13bb7ba0e25e9c7185`). The focused Bevy window rerun also passed (`validation/network-83841137f1eb473bb6dee2303de9920a`): Connect, TEST entry, HUD/options return, held keyboard movement, inventory selection, repeated break/pickup/place, return to selector and rejoin. The fixture harness completed successfully and stopped its owned processes. This supports focus as an explanation for the first window failure without changing focus/input behavior in the product.

Special equipment poses, special particle/debris types, tree-specific effects, native RNG/pool selection, all original blending/filtering behavior and matched reference recordings remain open.
