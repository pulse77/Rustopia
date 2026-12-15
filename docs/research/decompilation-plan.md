# Growtopia 2.994 decompilation plan

> Historical 2.994 scope. See the [Windows 5.62 roadmap](next-client-milestones.md) for current priorities.

## Outcome and language

Recover a buildable Rust implementation of the Windows 2.994 client using Bevy, with equivalent observable behavior. This follows the user's current language/engine choice in AGENTS.md and supersedes the earlier C++ preference. Recovered native signatures, classes and layouts remain analysis evidence; do not assume Rust or Bevy objects share the original ABI. This is a source reconstruction; binary identity is not required. Server implementation is outside scope. The v1 title/menu milestone and its remaining gaps are recorded in docs/research/title-reconstruction.md.

The final deliverable is an **open-source standalone Windows runtime replacing Growtopia.exe**. A user builds the source, supplies the original game assets, and runs the resulting executable; it reads the game's existing asset formats and behaves like the reference client. It must not depend on running the original EXE or require converting assets to invented formats. Publish recovered source and build instructions separately from proprietary assets/binaries, with dependency licenses recorded.

## References

- **Primary:** `gameFiles/Growtopia v2-994/Growtopia.exe`; Ghidra currently identifies it as x86-64 Windows PE. Verify the embedded version and record hashes before implementation.
- **Supporting:** APK/native libraries in Ghidra project folder `com.rtsoft.growtopia_2.994.apk`. Verify version, architecture, and actual symbol coverage. Use clearer names to guide Windows analysis, confirming matches through strings, constants, call graphs, and behavior.
- **Optional:** `gameFiles/Growtopia v2-994/vanilla-modern-items.dat`. Its format/version is unverified. It must not determine the reconstructed 2.994 schema.
- **Tools:** Existing Ghidra MCP project `GrowtopiaReversal-v2.994` for static analysis and annotations; suitable debugger/runtime tracing for dynamic confirmation; a reproducible C++ build and comparison harness.

## Milestones

1. **Inventory and baseline:** Hash inputs, identify dependencies/protection and analysis gaps, inventory APK native modules and symbols, and record repeatable client scenarios. Establish which behaviors require a controlled server.
2. **Program map:** Locate startup, main loop, assets, networking, UI, world state, rendering, input, and audio. Maintain an EXE-to-APK function map with addresses, evidence, and confidence. Recover signatures, structures, and virtual tables before translating pseudocode.
3. **First compiled slice:** Recover a bounded subsystem such as packet serialization or binary asset reading. Build it in Rust and compare original and reconstructed outputs on identical fixtures. For item data, recover the reader first; obtain compatible data or small format fixtures as needed.
4. **Runtime and startup:** Reconstruct initialization and dependency interfaces; produce a separate executable that loads the supplied assets and reaches the title screen. Document external components and replacements explicitly.
5. **Playable milestones:** Implement connection/world loading, tile rendering, player input/movement/collision, inventory and block interactions, then menus, effects, and audio. Recover behavior from the binaries rather than inventing substitute gameplay.
6. **Completion audit:** Verify normal and error paths, packet/state behavior, visual output, timing, resource lifetime, and remaining reachable code. Provide reproducible builds, scenarios, provenance, and a coverage ledger; unresolved placeholders mean the full decompilation is unfinished.

## Working method and acceptance

Repeat: locate a function -> corroborate APK/EXE correspondence -> recover Windows types and logic -> implement -> compare -> save evidence. Check assembly when pseudocode is ambiguous. Track every subsystem as mapped, implemented, or verified, with dependencies and blockers.

A milestone passes only its recorded checks. Full completion requires the reconstructed executable to reproduce the agreed client scenarios without relying on the original EXE to execute unrecovered game logic. Runtime checks must use the supplied 2.994 client as the reference; protect original files and keep at most one reference game instance running.

Ghidra's documented approach emphasizes correcting signatures and applying structures to improve decompilation: [official Ghidra guide](https://github.com/NationalSecurityAgency/ghidra/blob/master/GhidraDocs/GhidraClass/Beginner/Introduction_to_Ghidra_Student_Guide.html).
