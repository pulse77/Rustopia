# Native runtime verification, 2026-10-11

After the user handled login, the already-running patched Windows client was
observed in TEST. The original unpatched executable remained the static
authority; the patched process supplied runtime evidence. No game instance,
server or user data was replaced.

## Tools and boundaries

| Tool | Work performed |
| --- | --- |
| Ghidra MCP | Decompiled Windows DrawObject1402b8488, bob/shadow/scale helpers, the item reader and InventoryComponent renderer1401b7178. Full Windows assembly corroborated seed control flow where pseudocode jumps were consequential. Explicit program was `/WindowsGame/gameFiles/Growtopia v2-994/Growtopia.exe` in `GrowtopiaReversal-v2.994`. |
| Android named functions in the same Ghidra project | Located corresponding shared routines and corroborated call structure. No Android offsets or ABI assumptions were used for Windows memory reads. |
| Windows computer-use `sky`, through node_repl | Observed TEST and opened the inventory, then selected Wrench. Its name-only popup was visible; geometry and typography were compared with the reconstruction. Later unreliable occluded captures were excluded. No authentication UI was automated. |
| Python ctypes / Windows API | Opened the verified patched PID15560 with read/query rights0x1010 and called `ReadProcessMemory` for specific recovered item, world-object and GUI fields. Handles were closed afterward. No writes, injection, debugger attachment or process suspension occurred. |
| Rust tests and original-asset previews | Verified reconstructed rendering and native equations. These are separate from native execution and do not establish complete client parity. |

The runtime module base was verified as `0x7ff625300000`. The helpers take
PID and base explicitly, rather than assuming static Ghidra addresses remain
valid after ASLR. These historical addresses must be verified again for a
new process.

## Windows offsets actually read

All values below come from retained Windows code/assembly; scripts and raw
snapshots are under `evidence/` and `../item-selection-popup/`.

- Module RVA40a730 -> GameApp. GameApp+b20 is ItemInfoManager; manager+8
  points at item records, stride378. Item ID is+0, action is+4, texture type
  is+64, seed base/overlay are+c0/+c1 and their colors+c4/+c8.
- GameApp+b10 -> GameLogic; GameLogic+128 -> World. World+48 is the object
  collection. Map node+10 supplies the object value: X/Y at+8/+c, item ID
  at+10, count+12, flags+13, UID+14, spawn tick+18 and pickup tick+1c.
- Module RVA40b3b0 -> InventoryComponent. Its+e0/+e8 delimit the12-byte
  cached GUI records: item ID+0, center X+4, icon-top Y+8. Component+d8
  points at its position vector. Icon scale/margin/width are module RVAs
  40b4f4/40b500/40b504; viewport height/width are40a530/40a534.

Offsets are hexadecimal, not serialized file offsets. For example, the
in-memory action at+4 is32 bits despite the serialized reader consuming an
8-bit action. The scripts read only these selected structures, not credentials.

## What the snapshots established

`native-items-and-objects-snapshot.json` at14:24:04 UTC records Dirt(item2)
x3 and Dirt Seed(item3)x1 at identical coordinates `(1672,776)`. Item3's
live action was19. The visible cyan frame and count3 belonged to Dirt,
drawn behind the seed. Full Windows assembly confirms the action19 seed
branch draws its atlas layers and jumps past the generic frame call.

`native-isolated-seed-snapshot.json` at14:24:47 UTC records a separate
seed(item3)x1 at `(1354,778)` with a live spawn timestamp. The user's
subsequent screenshot independently shows the isolated seed without a frame.
The renderer therefore remains unchanged for ordinary seed frames.

The Wrench popup screenshot returned1596ms after click initiation with the
label visible. Its150px text width,180px padded box and approximately70px
height agree with original glyph metrics. Its position exposed the missing
icon inset: the reconstruction anchored to the outer frame instead of the
icon top. `runtime.rs` now adds10% of the frame height. Later read-only native
GUI geometry corroborates that inset. Pixel-perfect fade/frame pacing remains
unverified; the recovered300ms/2000ms/500ms schedule remains static evidence.
