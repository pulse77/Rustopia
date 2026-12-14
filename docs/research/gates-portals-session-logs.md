# Gates, portals and session diagnostics

The modern catalog at GrowtopiaServer/GrowtopiaGame/items.dat (v26, SHA-256 8002E037237735170EBC0D5B6210D8E4904CF9F460006DB38D9494B570CDCE3C) classifies Orange Portal 544 and Blue Portal 546 as action 26, collision 0. Dragon Gate 598 is action 31, collision 4. Both actions were absent from the request and subtype 3 placement filters. The existing type 4 collision predicate checks flag 0x40.

## Controls

- Punch a Dragon Gate to toggle it. The fixture still applies block damage.
- Wrench one door and set its ID to HOME. Wrench another, set Destination to :HOME and save. TEST:HOME targets that ID in TEST. The private fixture accepts a bare local ID when it does not name either fixture world. Other servers may require the colon.
- W or Up activates the door under the avatar. Space jumps. E uses the nearest door and right-click addresses a specific tile. Walk into a portal to activate it. A position correction onto another portal suppresses immediate return until the avatar leaves it.
- The fixture supports basic placement and toggling for action 31 and basic door routing for action 26. Other device-specific effects, gate crushing, artwork timing and authoritative live-server behavior are unverified.

Gameplay references include [Dragon Gate](https://growtopia.fandom.com/wiki/Dragon_Gate), [Portals](https://growtopia.fandom.com/wiki/Blocks/Portals) and [door target syntax](https://www.gt2015.com/support.php?q=7). The new keyboard shortcut and four-second diagnostic timeout are client choices.

## Per-connection diagnostics

Both debug and release builds create a file under %LOCALAPPDATA%\GrowtopiaRewrite\logs\sessions for each game connection. A redirect keeps the same log. Names include epoch milliseconds, process ID and a sequence number. Set GT_SESSION_LOG=0 before launch to disable. Each file stops after 20,000 lines. Older files are not automatically removed.

The log includes stage transitions, tile coordinates, item IDs, update flags, door form submission and whether a destination was set, activation eligibility, transport submission, recognized replies, position corrections and timeouts. A transport submission does not establish server acceptance. Unknown notices are recorded without contents. No raw packets, dialog text, destination values, chat, account names, tokens or credentials are written by this logger.

## Verification

Run cargo test in client. For the ignored gates_and_walk_in_portals test use a fresh isolated modern listener with GT_FIXTURE_PORT set to its port. The test checks door feedback when unset, two gate toggles, portal entry, arrival without a return loop, re-entry and a bare local ID. The collision test checks the closed and open gate against player movement. The preexisting sign-in log showed world entry but contained no door attempts. The original report cannot be attributed to a specific server rejection. Tests used the private fixture, without native or live-server comparison.
