# 5.43 PDB names carried over to the 5.63 dump

Date: 2026-12-20. Static analysis only; no client was launched.

## Result

- **9,007 functions in the 5.63 Ghidra program were renamed from 5.43 PDB names.** Each is tagged
  `pdb543-match-high`, and its plate comment names the 5.43 address and the evidence.
- **Accuracy:** all 9 matched pairs in `truth.tsv` are correct, with none wrong. One (`ProcessTileWeAreDirectlyOver`) did not
  match. Hand checks of sampled high-confidence propagated pairs were correct
  (`AddCustomTabContainer`, `AstralAuraBaseRenderObject::Init`, `TaskHint::TaskHint`).
- **Against the earlier Android 4.13 names:** 756 agree and 35 differ. Most differences come from
  Windows restructuring that Android 4.13 lacks, where the PDB name is right
  (`ConnectionScreenController::*`, `ParentalOptionsScreen::CreateEntityScreen`,
  `WebServerAuthPacketBuilder::CreatePacket`). 329 functions keep their Android-only names
  (`android-match-*` tags).
- **Medium matches were not applied.** There are 6,609 in `matches-5.43-to-5.63.tsv`: 1,438 anchored and
  5,171 propagated. A sampled medium propagated pair was wrong: 5.63 `0x1409ed690` loops over robots
  calling `Robot::Update` (Android's `RobotSystem::Update` is right), but was paired with 5.43
  `GameLogicComponent::IsDungeonWorld`. Review medium pairs one by one before using them.
- **Coverage is limited by how much the code changed.** Only about 5,000 functions have
  normalized code that is identical and unique on both sides. 5.43 has 25.3 MB of function code
  and 5.63 has 17.1 MB, so the compiler output differs widely. The rest come from shared strings,
  constants and call-graph propagation.

High matches for some classes the client mirrors: `NetAvatar` 52, `GameLogicComponent` 66,
`WorldTileMap` 31, `AvatarRenderer` 23, `WorldRenderer` 20, `NetControllerLocal` 2.

## Inputs

| Item | Value |
| --- | --- |
| Source | Ghidra `/GTSource/growtopia-mapped-image.bin` (5.43 x64 with `GT_x64_Release.pdb`, see `docs/research/5.43-pdb/README.md`), 234,027 functions |
| Target | Ghidra `/Modern/Growtopia-5.63-runtime-20261217T153153340Z.analysis.bin`, 74,442 functions at export |
| Image base | `0x140000000` on both |
| `ranges-5.43.jsonl` SHA-256 | `659e23e38a735a9176be287c687267ac1920aa5e009d1696dbe9c7fce0d3db94` |
| `ranges-5.63.jsonl` SHA-256 | `f2595de29ad70f052d690ca8f4491fd995f4f11d8f2463d7a7e76638a6c9593a` (also the list of names before the change) |
| `features-5.43.jsonl` SHA-256 | `a802a1d4b755a3ee4632370997cbde52c3fe88de3701be2fd39e94c35e59a455` |
| `features-5.63.jsonl` SHA-256 | `fbb72b84b87425b8e8326e4aba8e5e3601a1bfeb4bd543d1f64c44ca4c201419` |

The JSONL files stay outside the repository, next to the 5.63 snapshot (`…/snapshot-…/match-5.43/`).
`matches-5.43-to-5.63.tsv` is the matcher output that was applied (high rows only).

## Run order

Ghidra scripts run through the Ghidra MCP bridge when Ghidra was started with
`GHIDRA_MCP_ALLOW_SCRIPTS=1`; otherwise run them from Script Manager.

1. `ExportFunctionRanges.java <out.jsonl>` on each program (read-only; 27 s for 5.43, 10 s for 5.63).
   It replaces `ExportFunctionFeatures.java` here, which managed about 5 functions/s on 5.63.
2. `python function_features.py ranges.jsonl image.bin features.jsonl` for each side (Capstone;
   about 3 min for 5.43). The image must be the memory image (file offset = RVA).
3. `python match_versions.py features-5.43.jsonl features-5.63.jsonl --output matches.tsv
   --truth truth.tsv --crosscheck <earlier Android matches-apply.tsv>` (about 20 s).
4. `../5.62-exe/ApplyNameMatches.java matches.tsv high` on the 5.63 program, then save it.

`ApplyNameMatches.java` is the generalized applier: the TSV header sets the tag and source label,
names split only at top-level `::`, and later machine matches replace earlier ones (never hand-set
names). It has its own class name because Ghidra resolves scripts by class name. A first run under
the old name `ApplyFunctionMatches` loaded the unchanged copy from another script directory. That
run labelled the 9,007 functions as Android matches and split template names at the wrong `::`. The
rerun relabelled them all, and 621 empty namespaces with broken template names were deleted.

## Method notes

- **Normalized code hash:** RIP-relative operands, immediates of 0x10000 and above, and
  branches leaving the function are masked. Branches inside the function keep their offset from
  the entry. A "shape" hash keeps only the mnemonics.
- **Propagation is stricter than for Android → Windows.** Sizes must be within 0.6× of each other,
  and two functions that both reference strings must share one (`strict_similarity`).
- **Smoke test:** matching 5.63 against itself paired 54,814 of 72,126 functions, all with
  themselves.

## Gaps

- Medium pairs are unreviewed and unapplied.
- About 57,000 5.63 functions have no 5.43 name, including most functions under 24 bytes.
  A further round (call-graph voting as in `match_round2.py`, seeded with the high set) has not run.
- Names are matches, not confirmed facts. A name says what the function was called in 5.43,
  not that its 5.63 behaviour is unchanged.
- The coverage table (original function → Rust function) is the next step and is not built yet.
