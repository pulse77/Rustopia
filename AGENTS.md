# Project instructions

## Goal and target

- Reconstruct the Growtopia **2.994 Windows client** as buildable, runnable **Rust** source using the **Bevy game engine**, through decompilation and reverse engineering. This is the user's current language/engine choice and supersedes the older C++ preference. Aim for complete client behavior, not byte-for-byte binary matching or a server rewrite.
- The deliverable is an **open-source standalone runtime replacing Growtopia.exe**: compile the recovered source into a Windows executable that reads and uses the original game's asset formats and reproduces its behavior. The original EXE is an analysis/validation reference, not an execution dependency. A pseudocode export, launcher, or partial demonstration does not satisfy the goal. Keep proprietary binaries/assets separate from published source and record licenses for dependencies.
- This target supersedes the previous 2.42 target. The supplied reference executable is `Growtopia v2-994/Growtopia.exe` in this workspace. Preserve the executable, bundled assets, and supplied data files unchanged; put reconstruction outputs separately.
- Whenever running the original client for comparison or debugging, use only `patched/Growtopia-v2.994-debuggable/Growtopia.debuggable.exe` (absolute path: `.\patched\Growtopia-v2.994-debuggable\Growtopia.debuggable.exe`). The unpatched executable remains the authoritative static-analysis reference. Keep at most one reference-game instance running.
- Use the Windows EXE as the authoritative reference for behavior, protocol, types, and layouts. Use the Android 2.994 APK/native libraries to recover names and understand shared logic; verify correspondence before transferring conclusions or annotations. Do not copy Android ABI/layout assumptions into Windows code.
- Use the existing Ghidra MCP project `GrowtopiaReversal-v2.994`. Confirm the target program and pass its explicit program name when analyzing multiple binaries. Save verified annotations and keep source-to-binary provenance.
- `Growtopia v2-994/vanilla-modern-items.dat` is optional reference material, not a confirmed 2.994 database. Recover the 2.994 reader and establish format compatibility before using it as an acceptance fixture.
- Separate confirmed findings from hypotheses. Compilation alone does not establish compatibility: compare reconstructed logic and gameplay against the supplied 2.994 client. Report coverage and unresolved gaps honestly.
- See `docs/decompilation-plan.md` for historical milestones and completion criteria. Its older C++ language preference is superseded by this file. See `docs/title-reconstruction.md` for the implemented Rust/Bevy milestone and current evidence.

## Current phase and existing implementation

- The initial title-screen milestone is implemented in `title-client/` using Bevy 0.18.1. Continue from this code and recovered readers rather than restarting or creating a disconnected demonstration.
- The user's next goal is the actual game: recover and implement world loading, tile behavior, player movement/collision, inventory, gameplay interactions, and the client networking needed for those flows. Initial static research maps the connection flow and parts of the player controller; these are not implemented or runtime-verified yet. A server rewrite remains outside the goal.
- The first playable target is a controlled/private 2.994-compatible server. The user supplies `GrowtopiaServer/server` and confirms limited working login, world entry and block breaking; they authorize starting it later for validation. Treat it as a test fixture, preserve its existing data, and keep the original Windows client as the behavior/protocol authority.
- Next-stage research is recorded in `docs/player-movement-research.md`, `docs/server-connection-research.md` and `docs/next-client-milestones.md`. These passes are static: no original-client/server launch or live-memory inspection occurred. Follow their confidence labels and runtime validation checklists before claiming gameplay or network parity.
- The earlier instruction to omit networking applied to the title-only milestone. It is not a permanent exclusion from the complete client reconstruction. The current title build intentionally displays an offline message on Connect.
- `title-client/src/assets.rs` reads original RTPACK, RTTEX and RTFONT data. `save.rs` handles native VariantDB saves and credential algorithms. `render.rs`, `runtime.rs` and `secondary.rs` implement the title/menu flow. The renderer currently composes a CPU RGBA canvas presented through Bevy; that is an implementation choice, not the recovered Proton/OpenGL engine architecture or a requirement for future gameplay rendering.
- Build/run/package instructions are in `title-client/README.md`; `title-client/dist/Growtopia.exe` is a generated standalone build. Keep builds and validation outputs separate from the supplied game. New source is MIT licensed; resolved dependency license metadata is in `title-client/DEPENDENCIES.md`.

## What helped most during reverse engineering

- Use Android's named functions as a discovery map. Names such as `MainMenuCreate`, `OnlineMenuCreate`, `Background_Default`, `Surface::LoadRTTexture` and `RTFont::Load` substantially accelerated identification of the corresponding Windows routines. Android naming is supporting evidence, not proof of Windows behavior.
- Corroborate each match in Windows using strings and their cross-references, constants, call structure, asset filenames, and file bytes. Most title behavior was established through Ghidra decompilation, with focused assembly checks and asset inspection where needed.
- Reuse the existing analyzed Ghidra project and saved annotations. Confirm program identity; always specify the program explicitly. Save verified annotations and retain raw results and source-to-binary mappings under `docs/evidence/`.
- Apply the `reverse-engineer-anything` skill for shipped-binary analysis. Check its live MCP session when readiness is uncertain. Shell diagnostics do not establish MCP readiness: REA's Ghidra/Java paths can be configured only in its MCP environment and absent from the ordinary shell.
- REA successfully identified/admitted the Windows target in the title investigation, but its initial deep xref call timed out. The existing Ghidra MCP project provided the actual function analysis. Distinguish tools that identified the artifact from tools that returned behavioral evidence; do not claim a function dossier was returned when it was not.
- If a dynamically loaded Ghidra tool is absent from the callable tool map, inspect the configured bridge's advertised schema. During this investigation, schema-discovered read-only HTTP xref endpoints worked as a fallback. Discover the current endpoint rather than assuming an old port or bypassing access checks.
- Inspect original asset bytes alongside decompiled readers. RTTEX has an OpenGL lower-left row origin and padded texture dimensions distinct from original image dimensions. RTFONT supplies glyph metrics, embedded texture data and inline color records. These details mattered more to visual matching than reproducing screenshots with invented artwork or substitute fonts.
- If an essential analysis/debugging capability is unavailable and no supported alternative can establish the required behavior, stop and explain the specific access/tool needed so the user can add it. A failed optional tool call alone does not justify abandoning work that can continue with available evidence.

## Recovered foundations and verification limits

- The ordinary Windows save location is `%LOCALAPPDATA%\Growtopia\save.dat`, not necessarily the executable directory. The runtime supports an explicit save path for fixtures. Native save records, setting defaults, password encoding/checksums and machine-bound key derivation were recovered from Windows.
- Preserve unknown save records and untouched native byte strings/credential bytes. In particular, an unreadable machine-bound password must not be replaced by an empty password during an unrelated settings export. The reconstruction reads original saves without overwriting them; optional export requires a new output file.
- The Options label `UbiServices Profile ID` is derived by this client from a local disk volume serial. It was not recovered as a save record or fetched account identifier.
- Local Personal Settings flags/password checks and the Privacy checkbox callback were recovered. The Privacy callback changes app memory; its broader original persistence lifecycle remains unverified. Do not invent a save key for it.
- All 911 supplied standalone textures and five bitmap fonts passed parsing checks. Six tests covered the readers, malformed input, native save variants, credential algorithms and fixture round trips. Windows Bevy smoke checks covered GPU rendering, a keyboard text event, menu/settings flow and original theme audio. An export check verified edits while preserving untouched credential records and the source save.
- The original game was **not run during the title milestone**. Neither the original nor the debuggable reference executable was launched, and no debugger attachment or live-memory inspection occurred. Visual comparison used the user's three supplied screenshots. Only the reconstructed Rust client was run. Future notes must distinguish static analysis, screenshot comparison, reconstructed-runtime tests and observation of the original runtime.
- Supported asset/save formats and credential algorithms have the strongest evidence. Settled menu visuals, scaling and local behavior are fairly close. Cloud RNG/velocity, interpolation/fades, scrolling, full native text editing, startup sequences and some account-dependent branches remain approximate or incomplete. Compilation and Rust-only tests do not prove native behavioral parity.
- Do not imply that understanding title infrastructure established world, physics, inventory or protocol behavior. Recover those independently, using the patched original runtime and live-memory/debugger evidence when static analysis leaves consequential ambiguities.
- Detailed findings: `docs/title-reconstruction.md`, `docs/title-assets.md`, `docs/title-save.md`, and `docs/title-secondary-menus.md`. Reuse this evidence, and update coverage and remaining gaps as gameplay work progresses.

## Context7 documentation

Use Context7 MCP for current documentation whenever a task asks about a library, framework, SDK, API, CLI tool, or cloud service, including syntax, configuration, migration, library-specific debugging, setup, and CLI usage. Use it even when the answer seems familiar; prefer it over web search for library documentation.

Do not use it for refactoring, scripts written from scratch, business-logic debugging, code review, or general programming concepts.

1. Start with `resolve-library-id` using the library name and the user's question, unless an exact `/org/project` ID is provided.
2. Select by name match, relevance, snippet count, source reputation, and benchmark score. Retry alternate queries when needed; use version-specific IDs when a version is specified.
3. Use `query-docs` with the selected ID and the full question, scoped to one concept. Query distinct concepts separately unless their interaction is the question.
4. Use the fetched documentation in the answer.

# Repository
Periodically stage and commit stages to the repository for version control.
