# TEST chat bubbles

The supplied session.hpp plain input branch sent only action|log. The launcher builds a copy that also calls OnTalkBubble(sender netID, text, 0, 0) for each connected player. Slash commands retain their own handling. Both protocols use this synthetic choice. A console echo alone does not spawn speech. External listeners need the callback too.

## Windows map

Ghidra bridge decompile_function, explicit Growtopia.exe, WindowsGame/Growtopia v2-994, image base 140000000. Raw responses are named by function entry. The bridge was offline when saving annotations, so the mappings are recorded here.

- [1401ad2ec](../consumables/evidence/receiver-1401ad2ec.c) resolves the actor and prepares text. 1402a4188 finds or creates the actor bubble, then relayouts via 1402a4f74. Actor anchor is position plus half width on X, top on Y.
- 1402a4cfc appends, removing the oldest at four. 1402a4c88 collapses to the latest entry and 1402a4ac4 preserves its active start on replacement. Layout combines earliest start and latest expiry.
- 1402a4a64 stamps entry start and end. 1402a4b7c defaults to max(4000 ms, 90 ms per transformed length unit). Selectors 1 and 2 return 1000 and 2000 ms. Their call-site mapping remains unresolved. Rust uses default timing and counts Unicode scalars.
- 1402a4e2c and 14009186c give linear 300 ms in, final 1000 ms out and a draw threshold of 0.1. Background and text share the fade. The panel expands by 10 with an extra 3 on the right.

## Matched sample and limits

Patched 2.994 PID 9844, verified module base 0x7ff601ad0000, 1024x768 TEST, listener 5572. No heap probes or call tracing. Static manager RVA 0x2a4188 maps to 0x7ff601d74188 for that instance only. Native automation submitted chat. PrintWindow captured frame3 at 23:33:23.079 UTC on December 12, 2026. The ignored native_chat_sample test draws the same text at the reference anchor with original fonts. comparison.png shows native above Rust. The Rust crop uses a plain background. Frame corners, placement at other zooms, long text wrapping, inline formatting, special styles and modern 5.59 visuals remain approximations or unverified.

Testing timing callback queued 23:37:34.501 UTC. Capture file times and pixel RGB at (468,310) follow. These include capture latency.

| PNG | UTC | RGB |
|---|---|---|
| sample8 | 23:37:35.720 | 277d9e |
| sample35 | 23:37:38.004 | 40a3c1 |
| sample38 | 23:37:38.314 | 50bdd9 |
| sample40 | 23:37:38.525 | 60d5f0 |

The packaged multiplayer probe checked both recipients for the actor ID, text and console message. Chat passed before the later pickup failure in rust.log.txt. Both listener variants compiled. Only 2.994 was exercised live.
