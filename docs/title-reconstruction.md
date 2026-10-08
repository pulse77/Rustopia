# Growtopia 2.994 title-screen reconstruction

This session follows the user's explicit Rust/Bevy title-only request, overriding
the older C++ language preference for this bounded milestone. The standalone
runtime is `title-client`; the rest of the client is outside this milestone.

## Reference and tool identity

- Windows authoritative reference: `Growtopia v2-994/Growtopia.exe`, x86-64 PE,
  SHA-256 `924df8d59c759f61233eb6ee7b154ecbe73cba6be65081a485a26bfe35a006df`.
  The final hash remains identical to the initial REA `open_binary` identity.
- Existing Ghidra project: `GrowtopiaReversal-v2.994`; program `Growtopia.exe`.
- Supporting program: `libgrowtopia.so`, Android 2.994 arm64, image base 00100000.
  Android symbols guide names; Windows code confirms behavior and layout.
- REA live `binary_session` confirmed Ghidra 12.1.4 and Java 25.0.4.1; `open_binary`
  admitted the correct Windows target. Its initial deep xref request timed out
  after 300 seconds. Analysis proceeded using the already-analyzed supplied
  Ghidra project, without claiming REA returned a function dossier. The temporary
  REA session was closed. No shell diagnostic was used to infer MCP readiness.
- The configured Ghidra bridge's schema and read-only HTTP xref endpoints were
  used when dynamically loaded MCP xref tools were unavailable in the tool map.
  Decompilation and annotations used the existing MCP project, always selecting
  the program explicitly. Verified bookmarks were saved in that project.

## Source-to-binary map

| Feature | Windows function | Android corroboration | Reconstructed source |
|---|---|---|---|
| Title menu | 1402074d0 | MainMenuCreate 009141c8 | render.rs / runtime.rs |
| Four buttons, font scale, entry timing | 140208aa4 | AddMainMenuButton 00913a0c | render.rs |
| Coordinate mapping | 1400910b0 / 1400910dc / 140090fa8 / 140090fd4 | iPad/iPhoneMap | render.rs |
| Font fit helper | 1400302f0 | GetFontAndScaleToFitThisLinesPerScreenY | render.rs |
| Font selection (>480 screen dimension) | 14008fca0 / startup 1400a29fc | Shared font names | render.rs |
| Background constructor / render / hills | 14012cee8 / 14012d1e8 / 14012d6dc | Background_Default 00afd5c4 / Render 00afdee0 | render.rs |
| Title cloud count 20 and viewport initialization | 14012d584 | Background_Default | render.rs |
| Cloud depth bands and draw parameters | 14012a488 | Background_Clouds / Cloud::Init 00afa6c4 | render.rs |
| Login form | 14020d42c | OnlineMenuCreate 00a3992c | render.rs / runtime.rs |
| Options content / slider labels | 140216720 / 14002dcac | OptionsMenuAddScrollContent 009fa53c | render.rs |
| Text button border resources, padding and color | 14021eea0 | Shared Proton helpers | render.rs |
| RTTEX and RTFONT | 140081998 / 14005d15c | Surface::LoadRTTexture / RTFont::Load | assets.rs |
| Save path and VariantDB | 14009fbf0 / 14006ab4c | Windows-specific path verified | save.rs |
| Password decode / encode | 1400a4e10 / 1400a4c10 | Windows-only key/checksum recovery | save.rs |
| About / Personal / Privacy | 1401c9950 / 140219980 / 1402066d4 | Named Android menu builders | secondary.rs |

Raw decompiler results are retained in `docs/evidence/title`. Detailed format,
save and secondary-panel findings are in `title-assets.md`, `title-save.md` and
`title-secondary-menus.md`. They distinguish confirmed static findings from
inferences and unresolved account/platform branches.

## Implemented and verified

The Windows executable starts a real Bevy window, reads original assets directly,
loads the native save location, and renders the title and its offline menu flow.
It has no dependency on executing the original client, FMOD, Ubisoft Services,
SecureEngine or items.dat. No original executable was launched for validation;
the three user-supplied captures serve as visual references.

Six tests pass: all 911 original textures and five fonts; malformed texture/font
input and bounded decompression; every supported native save variant and
truncation; fixed-key password formula; native password edit/reload migration;
and available original-save byte-for-byte round trips. Both save fixtures were
read without exposing credential contents.

A real Windows Bevy smoke run passed title navigation, GrowID enablement,
keyboard text-event handling, Options controls, local Personal/Privacy settings,
About, and return to Title. The audio variant passed with the original OGG theme
decoded and a live audio sink. A GPU screenshot was inspected and confirmed the
actual window renders the menu; this is separate from offline canvas captures.
The export integration test passed edited name/music volume, preserved untouched
credential records, and confirmed the supplied save's hash was unchanged. Its
temporary exported save was removed after verification.
The packaged `dist/Growtopia.exe` also passed the window smoke flow at logical
1280x720; its GPU capture measured 1920x1080 with the host's 150% DPI scaling.

Frame comparisons crop the supplied Windows chrome to 1536x1152. In the sampled
empty backdrop region (x=1330..1480, y=0..85), RGB mean absolute channel error was
0.361 out of 255. The Options heading's white-pixel bounds were reference
(29,59)-(395,140), reconstructed (30,59)-(396,140); version text bounds were
reference (1367,1097)-(1518,1132), reconstructed (1365,1097)-(1518,1133).
These are localized checks, not a whole-screen pixel-equivalence claim. Images
and side-by-side comparisons are generated under ignored `title-client/validation`.
Native DPI scaling makes actual window captures softer than direct high-resolution
canvas output, matching the reference's general presentation.

## Remaining gaps and deliberate limits

- Cloud count, depth bands, size/opacity ranges and original artwork are recovered;
  RNG sequence, exact velocities and parallax time integration remain modeled.
  A fixed seed makes captures repeatable. Entry/bob timing is recovered, but
  original interpolation curves and fade behavior are not fully reproduced.
- Menus use measured/reference geometry and native scaling rules. Some secondary
  panel spacing, scrollbar/inertia behavior and account-dependent branches remain
  approximate. Options uses wheel scrolling; dragging its scrollbar is unfinished.
- Text entry currently supports append, deletion, select-all and Tab. Full native
  caret navigation, clipboard, IME, selection ranges and byte character filtering
  remain gaps. The scripted input check validates Bevy event handling, not every
  native keyboard/mouse path.
- Fullscreen loading is supported. F11/window preference changes are not exposed.
  Small-screen font-file switching and splash/consent startup sequences are not
  fully reproduced.
- Original saves stay read-only. Optional export writes only to a new output file;
  original automatic save timing and overwrite behavior are intentionally absent.
  Privacy's recovered callback changes memory only; broader persistence is unknown.
- Main theme and click playback work. Exact music remapping, About music changes
  and staggered tile-created sounds are not yet reproduced.
- Connect intentionally shows an offline notice. Network, account registration,
  world/gameplay and items.dat are outside this title milestone.

This is a working bounded title-menu runtime, not a complete client rewrite or a
claim of pixel-perfect compatibility. Proprietary assets/binaries remain outside
the source deliverable. New source is MIT licensed; Cargo license metadata is
recorded in `title-client/DEPENDENCIES.md`.
