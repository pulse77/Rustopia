# TEST chat bubbles

The supplied `session.hpp` plain input branch sent only `action|log`. The
launcher builds a copy that also calls `OnTalkBubble(sender netID, text, 0, 0)`
for each connected player. Slash commands retain their own handling. Both
protocols use this synthetic choice. A console echo alone does not spawn
speech. External listeners need the callback too.

## Windows map

Ghidra bridge `decompile_function`, explicit Growtopia.exe, WindowsGame/Growtopia
v2-994, image base 140000000. Raw responses are named by function entry. The
bridge was offline when saving annotations, so the mappings are recorded here.

- 1401ad2ec resolves the actor and prepares text. 1402a4188 finds or creates the
  actor bubble, then relayouts via 1402a4f74. Actor anchor is position plus half
  width on X, top on Y.
- 1402a4cfc appends, removing the oldest at four. 1402a4c88 collapses to the
  latest entry and 1402a4ac4 preserves its active start on replacement. Layout
  combines earliest start and latest expiry.
- 1402a4a64 stamps entry start and end. 1402a4b7c defaults to
  max(4000 ms, 90 ms per transformed length unit). Selectors 1 and 2 return 1000
  and 2000 ms. Their call-site mapping remains unresolved. Rust uses default
  timing and counts Unicode scalars.
- 1402a4e2c and 14009186c give linear 300 ms in, final 1000 ms out and a draw
  threshold of 0.1. Background and text share the fade. The panel expands by 10
  with an extra 3 on the right.

## Matched sample and limits

Patched 2.994 run in world TEST at 1024x768. No heap probes or call tracing.
Static manager RVA `0x2a4188` was verified against that instance only. Native
automation submitted chat; captured frames measured the fade at the expected
pixel. The ignored `native_chat_sample` test draws the same text at the
reference anchor with original fonts.

Frame corners, placement at other zooms, long text wrapping, inline formatting,
special styles and modern 5.59 visuals remain approximations or unverified.

The packaged multiplayer probe checked both recipients for the actor ID, text
and console message. Chat passed before a later pickup failure. Both listener
variants compiled. Only 2.994 was exercised live.
