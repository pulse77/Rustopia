// SPDX-License-Identifier: MIT
// Successor of ApplyFunctionMatches.java (kept unchanged so older checkouts
// still work; Ghidra resolves scripts by class name, so a changed copy under
// the same name can be shadowed by another script directory).
// Applies proposed names from match_functions.py, match_round2.py or
// ../5.43-names/match_versions.py (matches.tsv) to the Windows dump program.
//
// - The header may carry "source=<label> tag=<prefix>" (match_versions.py writes
//   "source=5.43_PDB tag=pdb543-match-"); without them it is Android 4.13 and
//   "android-match-".
// - A name set earlier by any of these scripts (any *-match-* tag) may be replaced
//   by a later file, so 5.43 PDB names supersede Android guesses.
//
// - Asks which confidence levels to apply (default: high only).
// - Only renames functions that still have a default name (FUN_...) or a name
//   this script set earlier; never overwrites a name set by hand.
// - Recreates the C++ namespace path (NetAvatar::OnJump -> namespace NetAvatar).
// - Tags each renamed function "android-match-<confidence>" and records the
//   evidence in its plate comment, so matches stay distinguishable from facts.
// - Refuses to run if the image base differs from the TSV header.
//@category GrowtopiaRewrite
import ghidra.app.script.GhidraScript;
import ghidra.app.util.NamespaceUtils;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.FunctionTag;
import ghidra.program.model.symbol.Namespace;
import ghidra.program.model.symbol.SourceType;

import java.io.File;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.Arrays;
import java.util.List;

public class ApplyNameMatches extends GhidraScript {

    private static final String DEFAULT_TAG = "android-match-";
    private static final String MATCH_TAG = "-match-";

    @Override
    public void run() throws Exception {
        File tsv = getScriptArgs().length > 0 ? new File(getScriptArgs()[0])
            : askFile("Select matches.tsv (from match_functions.py)", "Apply");
        List<String> lines = Files.readAllLines(tsv.toPath(), StandardCharsets.UTF_8);
        if (lines.isEmpty() || !lines.get(0).startsWith("# image_base=")) {
            throw new IllegalArgumentException("Not a matches.tsv file");
        }
        long expectedBase = Long.decode(lines.get(0).substring("# image_base=".length()).split(" ")[0]);
        String tagPrefix = headerValue(lines.get(0), "tag", DEFAULT_TAG);
        String source = headerValue(lines.get(0), "source", "Android_4.13").replace('_', ' ');
        if (expectedBase != currentProgram.getImageBase().getOffset()) {
            throw new IllegalStateException("Image base does not match the TSV; wrong program?");
        }
        // A round-2 file (match_round2.py) carries only "round2" rows: apply them without asking.
        boolean round2File = lines.size() > 0 && lines.get(0).contains(" round2 ");
        String choice = round2File ? "round2" : getScriptArgs().length > 1 ? getScriptArgs()[1].replace("+", " + ") : askChoice("Apply matches", "Which confidence levels?",
            Arrays.asList("high", "high + medium", "round2"), "high");
        boolean includeMedium = choice.equals("high + medium");

        int renamed = 0, skippedManual = 0, missing = 0, lowConfidence = 0, failed = 0;
        for (String line : lines) {
            if (line.isEmpty() || line.startsWith("#")) {
                continue;
            }
            monitor.checkCancelled();
            String[] f = line.split("\t", -1);
            Address entry = toAddr(Long.decode(f[0]));
            String androidEntry = f[1], fullName = f[2], confidence = f[3], score = f[4], method = f[5];
            String evidence = f.length > 6 ? f[6] : "";
            boolean wanted = choice.equals("round2") ? confidence.equals("round2")
                : confidence.equals("high") || (includeMedium && confidence.equals("medium"));
            if (!wanted) {
                lowConfidence++;
                continue;
            }
            if (fullName.startsWith("FUN_")) {
                continue;   // the Android side has no name either
            }
            Function function = getFunctionAt(entry);
            if (function == null) {
                missing++;
                continue;
            }
            boolean ours = function.getTags().stream().anyMatch(t -> t.getName().contains(MATCH_TAG));
            if (function.getSymbol().getSource() == SourceType.USER_DEFINED && !ours) {
                skippedManual++;
                continue;
            }
            try {
                int split = lastTopLevelSeparator(fullName);
                String name = split < 0 ? fullName : fullName.substring(split + 2);
                Namespace namespace = currentProgram.getGlobalNamespace();
                if (split > 0) {
                    namespace = NamespaceUtils.createNamespaceHierarchy(fullName.substring(0, split),
                        currentProgram.getGlobalNamespace(), currentProgram, SourceType.ANALYSIS);
                }
                function.setParentNamespace(namespace);
                function.setName(name, SourceType.ANALYSIS);
                for (FunctionTag tag : function.getTags()) {
                    if (tag.getName().contains(MATCH_TAG)) {
                        function.removeTag(tag.getName());
                    }
                }
                function.addTag(tagPrefix + confidence);
                function.setComment("Name proposed from " + source + " " + androidEntry + " (" + confidence
                    + ", score " + score + ", " + method + "): " + evidence
                    + "\nA match, not a confirmed fact; verify before relying on it.");
                renamed++;
            } catch (Exception e) {
                printerr("Failed at " + entry + " -> " + fullName + ": " + e.getMessage());
                failed++;
            }
        }
        println(String.format("Renamed %d functions; %d hand-named functions left alone; %d entries without a "
            + "function; %d below the chosen confidence; %d failures.",
            renamed, skippedManual, missing, lowConfidence, failed));
    }

    /** Index of the last "::" outside template brackets, or -1. */
    private static int lastTopLevelSeparator(String name) {
        int depth = 0, found = -1;
        for (int i = 0; i < name.length() - 1; i++) {
            char c = name.charAt(i);
            if (c == '<') {
                depth++;
            } else if (c == '>' && depth > 0) {
                depth--;
            } else if (depth == 0 && c == ':' && name.charAt(i + 1) == ':') {
                found = i;
                i++;
            }
        }
        return found;
    }

    /** Value of " key=value" in the header line, or the fallback. */
    private static String headerValue(String header, String key, String fallback) {
        for (String part : header.split(" ")) {
            if (part.startsWith(key + "=")) {
                return part.substring(key.length() + 1);
            }
        }
        return fallback;
    }
}
