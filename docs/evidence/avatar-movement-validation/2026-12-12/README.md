# Flat-ground movement in TEST, 2026-12-12

The patched Growtopia.debuggable.exe was verified by path, PID 8080, module
name and base (session.json includes SHA256). Walk capture ended 16:23:47 UTC.
The user moved left, released and jumped. The existing read-only
docs/evidence/avatar-parity-research/integration/poll_reference.py collected
97 idle samples and 6145 samples over 65 seconds. The gzip files contain the
original JSON. No hooks or debugger were used. Samples can span updates.

Windows image base 0x140000000, app global 0x14040a730, RVA 0x40a730.
Read the pointer at live base 0x7ff6b3890000 + RVA, then app+0xb10 to game,
game+0x180 to avatar. App+0x2ec is tick, +0x308 is delta ms. Avatar+8
is XY, +0x18c/+0x19c are encoded velocity, +0x250/+0x260/+0x270 are gravity,
acceleration and cap. See docs/research/player-movement-research.md for Windows
OnUpdate 0x14023e024, gravity 0x1402418a4 and jump 0x14024bcd8.

Observed acceleration 1200, gravity 1000 and speed cap 250. At tick 274731
the 19 ms sample shows vx -227.2 after -250. Tick 275894 shows vy -450,
Y 763. Minimum Y 665 from floor 770. Of all 6145 polls, 6077 reported
17 ms, 63 reported 18, four reported 19 and one reported 16. These are
poll counts, not frame counts. The Rust subdivision threshold of 19 ms
is a policy to keep those updates intact, not a recovered native maximum.

Capture server PID 7280 connection 5 seq 490/495/500 showed X 1602/1639/1688
at vx 61.2/250/250. Rust connection 6 reproduced these positions and speeds.
The Rust probe releases jump early and reached Y 671. Its 99 px rise is
not a held-jump comparison. The separate held-jump regression reaches 105 px.
Input phase, jump packet scheduling and long-frame behavior remain unverified.
