// SPDX-License-Identifier: MIT
// Applies Windows import names recovered by resolve_dump_imports.py (dump-imports.tsv)
// or emulate_xps_stubs.py (xps-stubs.tsv) to a
// runtime-dump program: each resolved slot becomes a pointer with an external
// reference (library!name) and a label, so the decompiler prints the call by
// name. Unresolved called slots get a bookmark for later review.
//
// Safety: refuses to run if the image base differs from the TSV header, and
// skips any slot whose current 8 bytes differ from the dumped value (wrong
// program or different dump).
//@category GrowtopiaRewrite
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.data.Pointer;
import ghidra.program.model.data.PointerDataType;
import ghidra.program.model.listing.Data;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.Instruction;
import ghidra.program.model.symbol.ExternalLocation;
import ghidra.program.model.symbol.ExternalManager;
import ghidra.program.model.symbol.RefType;
import ghidra.program.model.symbol.Reference;
import ghidra.program.model.symbol.ReferenceManager;
import ghidra.program.model.symbol.SourceType;

import java.io.File;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.List;

public class ApplyDumpImports extends GhidraScript {

    @Override
    public void run() throws Exception {
        File tsv = getScriptArgs().length > 0 ? new File(getScriptArgs()[0])
            : askFile("Select dump-imports.tsv or xps-stubs.tsv", "Apply");
        List<String> lines = Files.readAllLines(tsv.toPath(), StandardCharsets.UTF_8);
        if (lines.isEmpty() || !lines.get(0).startsWith("# image_base=")) {
            throw new IllegalArgumentException("Not a dump-imports.tsv file");
        }
        String header = lines.get(0);
        long expectedBase = Long.decode(header.substring("# image_base=".length()).split(" ")[0]);
        long actualBase = currentProgram.getImageBase().getOffset();
        if (expectedBase != actualBase) {
            throw new IllegalStateException(String.format(
                "Image base 0x%x does not match TSV 0x%x; wrong program?", actualBase, expectedBase));
        }
        println("Applying to " + currentProgram.getName() + " from " + tsv.getName() + " (" + header + ")");

        ExternalManager externals = currentProgram.getExternalManager();
        ReferenceManager references = currentProgram.getReferenceManager();
        int applied = 0, mismatched = 0, codeSlots = 0, bookmarked = 0, failed = 0, stubThunks = 0, stubComments = 0;

        for (String line : lines) {
            if (line.isEmpty() || line.startsWith("#")) {
                continue;
            }
            monitor.checkCancelled();
            String[] f = line.split("\t", -1);
            Address slot = toAddr(Long.decode(f[0]));
            long expected = Long.parseUnsignedLong(f[1].substring(2), 16);
            String library = f[2], name = f[3], others = f[4], kind = f[5], via = f[6], refs = f[7];

            long actual;
            try {
                actual = getLong(slot);
            } catch (Exception e) {
                mismatched++;
                continue;
            }
            if (actual != expected) {
                mismatched++;
                continue;
            }
            if (kind.equals("unresolved")) {
                createBookmark(slot, "DumpImports",
                    "Called slot not resolved: target " + via + ", " + refs + " code refs");
                bookmarked++;
                continue;
            }
            if (kind.equals("callsite_stub") || kind.equals("redirect_stub")) {
                // From emulate_xps_stubs.py: the address is a protector stub that game code calls
                // directly. Make it a thunk so calls to it decompile as calls to the real target.
                try {
                    Function target;
                    String label;
                    if (kind.equals("callsite_stub")) {
                        ExternalLocation location = externals.getUniqueExternalLocation(library, name);
                        if (location == null) {
                            location = externals.addExtFunction(library, name, null, SourceType.IMPORTED);
                        }
                        target = location.getFunction();
                        label = library + "!" + name;
                    } else {
                        target = getFunctionAt(toAddr(Long.decode(name)));
                        label = name;
                    }
                    Function stub = getFunctionAt(slot);
                    if (stub == null) {
                        stub = createFunction(slot, null);
                    }
                    if (stub == null || target == null) {
                        setEOLComment(slot, "protector stub -> " + label + " (emulated; no function created)");
                        stubComments++;
                        continue;
                    }
                    stub.setThunkedFunction(target);
                    setEOLComment(slot, "protector stub -> " + label + " (emulated, " + refs + " call sites)");
                    stubThunks++;
                } catch (Exception e) {
                    printerr("Failed stub at " + slot + ": " + e.getMessage());
                    failed++;
                }
                continue;
            }
            Instruction instruction = getInstructionContaining(slot);
            if (instruction != null) {
                // Slot bytes were disassembled as code; leave the listing alone, only comment.
                setEOLComment(slot, "dump import: " + library + "!" + name);
                codeSlots++;
                continue;
            }
            try {
                ExternalLocation location = externals.getUniqueExternalLocation(library, name);
                if (location == null) {
                    location = kind.equals("function")
                        ? externals.addExtFunction(library, name, null, SourceType.IMPORTED)
                        : externals.addExtLocation(library, name, null, SourceType.IMPORTED);
                }
                Data existing = getDataAt(slot);
                if (existing == null || !(existing.getDataType() instanceof Pointer)) {
                    clearListing(slot, slot.add(7));
                    createData(slot, PointerDataType.dataType);
                }
                for (Reference old : references.getReferencesFrom(slot)) {
                    references.delete(old);
                }
                references.addExternalReference(slot, 0, location, SourceType.IMPORTED, RefType.DATA);
                createLabel(slot, name, true, SourceType.IMPORTED);
                if (!others.isEmpty()) {
                    for (String alias : others.split(",")) {
                        String label = alias.contains("!") ? alias.substring(alias.indexOf('!') + 1) : alias;
                        if (!label.equals(name)) {
                            createLabel(slot, label, false, SourceType.IMPORTED);
                        }
                    }
                }
                setEOLComment(slot, "dump import " + library + "!" + name + " (" + via + ", "
                    + refs + " code refs" + (others.isEmpty() ? "" : "; also " + others) + ")");
                applied++;
            } catch (Exception e) {
                printerr("Failed at " + slot + " " + library + "!" + name + ": " + e.getMessage());
                failed++;
            }
        }
        println(String.format("Applied %d import names; %d protector stubs made thunks (%d only commented); "
            + "%d slots skipped as code; %d unresolved bookmarked; %d value mismatches skipped; %d failures.",
            applied, stubThunks, stubComments, codeSlots, bookmarked, mismatched, failed));
        if (mismatched > 0) {
            println("Mismatches mean this program's bytes differ from the dump the TSV came from.");
        }
    }
}
