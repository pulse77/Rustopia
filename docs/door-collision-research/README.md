# Access Door Collision

## Implemented

Air Duct2796 is already noncolliding background (collision0). Air Vent2810
and ordinary access doors use collision3: pass if the actor can edit the
controlling lock, or if the door's tile flags contain0x80. Permissions use
the actor's signed `userID`, never `netID`. Resolution is own lock extra,
parent lock index, then the world's lock; an unowned world permits passage.
Public locks, owners and explicit access lists are supported. Missing IDs
do not borrow a network identity. Malformed parent references fail explicitly.

VIP Entrance3798 (collision6) uses its own extra's owner/access/public state,
not the parent or world lock. Missing extra remains solid even with public
flags. Existing collision4 (closed unless0x40) and9 (solid iff0x40) rules
remain separate. Removing a world lock through an authoritative tile edit
discards its cached permissions.

Network sign/lock extras are now typed and bounded. Guild tail bytes are
preserved/aligned using **v9 extension word0**, corresponding to native
ItemInfo+0x74. Initial u16 item flags are a different field (+0x72); VIP3798
is a regression fixture for this distinction. Guild-only grants are not
implemented.

## Finding Ledger

Static target is `/WindowsGame/Growtopia v2-994/Growtopia.exe` in the existing
`GrowtopiaReversal-v2.994` Ghidra project, image base0x140000000.
[Identity](evidence/static/identity.json) was confirmed. Ghidra supplied the
decompilation/assembly below; REA's session check reported no open target and
was not the provider of these behavioral results. Android names are supporting
discovery evidence only. Verified Door Collision bookmarks were saved in Ghidra.

| Finding | Windows evidence | Status |
| --- | --- | --- |
| Access-door and VIP predicates | [14028e780](evidence/static/14028e780.c), predicate-assembly.json | Implemented; native denied/owner endpoints checked |
| Own/parent/world permission precedence | [1402928b8](evidence/static/1402928b8.c), access-assembly.json | Implemented; parsed/synthetic tests |
| Public tile, owner and exact access list | [1402972f0](evidence/static/1402972f0.c) | Implemented; five-mode network probe |
| Actor argument is userID+0x1e4 | avatar-update-assembly.json, [140242268](evidence/static/140242268.c), [140255e28](evidence/static/140255e28.c) | Implemented; native IDs read |
| World lock IDs and registration | [14027c04c](evidence/static/14027c04c.c), [14029bb88](evidence/static/14029bb88.c) | Exact ID predicate retained; last registered lock wins |
| Extra2/3 and guild tail layout | [14029404c](evidence/static/14029404c.c), prior items reader1402753f4 | Implemented parser; signed lists/truncation/tail tests |
| Adventure/team/guild collision | [14028e780](evidence/static/14028e780.c) | Partially researched, not implemented |
| Transient door opening presentation | [1402508f8](evidence/static/1402508f8.c), tile+0x4c | Not implemented |

Modern metadata authority is the directly decoded
`Growtopia v2-994/items.dat`, version26,16434records,5713975bytes, SHA256
`0482dec215c2a579e1dab182016d0d11c7fe24ec73f53243e871795a66230b2a`.
[Catalog](evidence/catalog.json) contains IDs, category, collision and native
property flags. `catalog-probe.py` uses the existing checked modern decoder;
no legacy file was used as metadata authority. Modern values do not establish
compatibility with the native network item reader.

## Native Runtime Evidence

Only the approved patched executable was launched; the supplied EXE/assets
were unchanged. `read-native-collision.py` verifies the executable path,
PID/module identity and fresh ASLR base on every read. It uses only
QueryFullProcessImageName/Toolhelp/ReadProcessMemory, no writes or injection.

[Raw snapshots](evidence/runtime-pid30168/) contain UTC timestamps, module hash,
PID30168, module base0x7ff6f2e50000 and raw128-byte tile records. These are
historical addresses, not constants for future probes. For example:
app global RVA0x40a730 =0x14040a730-0x140000000;
live global address0x7ff6f325a730 =base+RVA. Live app+0xb10 selects game,
game+0x128 world and game+0x180 local avatar. World tile vector+0x28/+0x30
was checked as6000records*0x80,100x60. World lock pointer is+0x138.
Avatar position+8, size+0x10 and userID+0x1e4 were read. Catalog stride0x378
was checked against stored IDs and collision+0x6c.

The user performed movement/rejoin actions and authentication. Sky returned
a targetable original-client window and the initial in-world screenshot.
It was stopped with the physical Escape key during the next observation;
no further Computer Use input was sent. Subsequent evidence is read-only
memory plus user-reported actions, not agent-operated UI screenshots.

| Scene | Native endpoint | Rust fixture endpoint | Result |
| --- | --- | --- | --- |
| Denied lock owner999, Air Vent2810 at54,24 |1708,770|1708,770| Exact endpoint match |
| Owner actor703, access doors and VIP pass, closed Steam Door at74,24 |2348,770|2348,770| Exact endpoint match |
| Unowned | Not captured |2092,770(VIP blocks)| Rust-only |
| Explicit access list | Not captured |2092,770(VIP blocks)| Rust-only |
| Public | Not captured |2348,770| Rust-only |

The first baseline snapshot had user701 and position1606,770; the later
denied/owner snapshots have user703 after reconnection. Permissions were
verified afresh, not inferred from a reused heap pointer. Native denied
foreground2810/class3, tile flags2, parent2349, lock owner999; owner snapshot
has lock/VIP owner703. Native Steam Door flags were0 at74 and0x40 at76.
Only final collision positions were compared, not full movement curves,
frame timing or every individual door family.

The user observed a strange red lock-area barrier and described the second
vent as locked. The fixture intentionally includes parent indexes on access
doors (even though a world lock could suffice), and marks the vent at56 public.
Retained memory places the denied collision stop against tile54. Do not treat
this synthetic fixture's boundary rendering or the user's relative naming as
proof of official world-lock presentation. Boundary presentation needs a
separate scene/comparison. Steam Door punch toggling was user-observed but its
full message/presentation path was not verified here.

### World Locks Versus Area Locks

User correction,2026-10-12, with a screenshot of the owner fixture:
a World Lock protects the entire world globally and does **not** create
per-door or per-section regional outlines. Explicit area locks (Small Lock,
Big Lock, etc.) protect a bounded group of nearby tiles and have coverage
regions/outlines. Exact coverage counts and selection rules still need recovery.

The fixture's parent references to the World Lock produced misleading isolated
green/red regions. This is a fixture construction error, not behavior to copy
into the reconstructed client. Future world-lock-only comparison scenes should
use global world-lock resolution without fabricated per-tile area-lock parents.
Test parent-lock behavior separately with an actual explicit area lock and its
coverage. Keep these permission scopes distinct when implementing overlays.

## Repeatable Verification

From the workspace:

```powershell
cd title-client
cargo test --locked --no-default-features
cargo build --release --locked
./scripts/build-door-fixture.ps1
./scripts/validate-doors.ps1
```

The copied fixture uses in-memory maps only, separate UDP17360/HTTP17361,
and refuses to replace foreign listeners. Validation stops only its own
fixture. `--door-probe TEST` runs actual server-delivered map parsing and
deterministic player stepping for denied/unowned/access/owner/public. It
requires fixture item IDs and deliberately distinct user/net identities.
This is client validation against controlled test policy, not a server rewrite.
The native comparison listener remains on UDP17091/HTTP80 for the user's scene.

Raw session logs remain under `title-client/target/door-fixture/logs/`:
native `session-2026-10-11T22-58-55.657Z-pid33816` and isolated final probe
`session-2026-10-11T23-11-48.304Z-pid17660`. Each has traffic payloads and
input hashes. Retained probe output/manifest is [evidence/validation](evidence/validation/).

Final verification:127 tests passed with `cargo test --locked --no-default-features`;
release build/package succeeded and the packaged executable passed all five
network-probe modes. `title-client/dist/growtopia-rs.exe` SHA256 is
`43f4255e1ae380a7f35e9573a5effa5f3341974c1ce48d12df18980d70d81c75`.
Compilation/tests do not establish native coverage beyond the two endpoint
comparisons above.

## Remaining Gaps

Update: ordinary named Public-checkbox wrench dialogs and authoritative
subtype5 tile replacement are implemented in the
[door-wrench pass](../door-wrench-research/README.md). The current copied
world-lock fixture no longer emits fabricated parent regions. Historical
native snapshots above retain the original fixture bytes unchanged.

- Guild-only access: protocol>35, extra guildID+0xf0, local guildID+0x164,
  rank+0x170 and permission flags0xc0 need a matched transport/runtime scene.
- Collision8 adventure doors: Locked Adventure Door4698 checks five local
  pointer slots+0x358 for item1696, not an assumed whole-inventory count.
  Other IDs consult avatar+0x388/+0x389/+0x38a. Their state transport remains unresolved.
- Collision10 team doors,11 guild entrances and12 Storm Cloud remain explicit
  unsupported collision cases; do not claim all special-door parity.
- Dynamic lock/access-list update messages beyond single-tile subtype5, transient
  door-open visual state, boundary overlays and punch-toggle messaging remain
  incomplete. This change does not establish those flows.
