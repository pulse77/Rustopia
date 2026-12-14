# Live particle pool probe

2026-10-17, read-only Windows process sampling. The freshly checked process
was PID24720, approved patched reference path, module base7ff62aeb0000,
module size5468160. Process identity was checked with PowerShell MainModule
and each helper checked QueryFullProcessImageNameW and the supplied base MZ.
These addresses are historical capture values, not reusable configuration.

Windows getter1400a6e70 reads global14040a730 app pointer then app+b10 game.
Getter1401b4b9c returns game+130's renderer pointer. OnBuild1400b626c passes
renderer+200 decimal (0xc8) to Add14019a410. Constructor140199ef4 writes512
to ParticleSystem+0, allocates512*0x40 records and stores their pointer at+8.
Fresh static getter/constructor evidence is animation-pool-root-layout.json;
the already recovered Add initializer writes type+8, position+c/+10,
velocity+14/+18, angle+1c, scale+20, auxiliary+24, remaining+28, frame+34,
and priority+3c. The live pool count was512, agreeing with this layout.

RVA calculation: app global14040a730 - static image140000000 =40a730.
Live app-global address7ff62aeb0000+40a730=7ff62b2ba730. The helper follows
fresh live pointers each iteration; observed game90e28f0, rendererea9b040,
systemea9b108, poolea9d5c8. Only that bounded32KiB old-style pool is read,
in4KiB chunks, retaining active type1/35 records including raw64-byte data.
No memory writes, process injection, pausing, debugger, UI or credential
access occurs. The selected-item fieldgame+1f0 contextualizes captures.

First45-second recording began12:16:49.708UTC. Selection changed3 to228,
but it retained no active type1/35 record. The2-second diagnostic began
12:18:12.991UTC and verified a full type histogram of512 zero records at
rest. An extended90-second recording began12:17:53.163UTC. These empty
samples alone do not establish the effects' use-time state or acceptance;
the user's reported puff/splash needs an action-correlated positive capture.
