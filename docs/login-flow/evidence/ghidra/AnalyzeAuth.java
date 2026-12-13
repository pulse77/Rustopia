// Disassemble selected Growtopia 5.59 runtime-image ranges, create functions at
// padding-delimited entries, and decompile functions containing auth anchors.
import java.io.File;
import java.io.PrintWriter;
import java.util.*;

import ghidra.app.cmd.disassemble.DisassembleCommand;
import ghidra.app.cmd.function.CreateFunctionCmd;
import ghidra.app.decompiler.*;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.*;
import ghidra.program.model.listing.*;

public class AnalyzeAuth extends GhidraScript {
    private String readCString(Address address, int max) {
        StringBuilder builder = new StringBuilder();
        try {
            for (int i = 0; i < max; i++) {
                byte value = currentProgram.getMemory().getByte(address.add(i));
                if (value == 0) break;
                if (value >= 0x20 && value < 0x7f) builder.append((char) value);
                else builder.append('.');
            }
        } catch (Exception e) {
            return "";
        }
        return builder.toString();
    }

    private void disassembleRange(Address start, Address end) {
        AddressSetView set = new AddressSet(start, end);
        DisassembleCommand command = new DisassembleCommand(start, set, false);
        command.applyTo(currentProgram, monitor);
        println("disassembled " + start + "-" + end);
    }

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        File outDir = new File(args[0]);
        outDir.mkdirs();
        long startOffset = Long.parseLong(args[1], 16);
        long endOffset = Long.parseLong(args[2], 16);
        String[] anchors = Arrays.copyOfRange(args, 3, args.length);
        AddressSpace space = currentProgram.getAddressFactory().getDefaultAddressSpace();
        Address start = space.getAddress(Long.toHexString(startOffset));
        Address end = space.getAddress(Long.toHexString(endOffset));
        disassembleRange(start, end);

        // Entry candidates: first byte after a run of int3/padding.
        List<Address> entries = new ArrayList<>();
        Address cursor = start;
        int padding = 0;
        while (cursor.compareTo(end) < 0) {
            int value = currentProgram.getMemory().getByte(cursor) & 0xff;
            if (value == 0xcc || value == 0x90) {
                padding++;
            } else {
                if (padding >= 3) entries.add(cursor);
                padding = 0;
            }
            cursor = cursor.add(1);
        }
        // Also treat an anchor's own address as a candidate when no padding precedes it.
        for (String anchor : anchors) entries.add(space.getAddress(anchor));

        DecompInterface decompiler = new DecompInterface();
        decompiler.toggleCCode(true);
        decompiler.toggleSyntaxTree(false);
        decompiler.setSimplificationStyle("decompile");
        decompiler.openProgram(currentProgram);

        Set<Long> anchorsSet = new HashSet<>();
        for (String anchor : anchors) anchorsSet.add(Long.parseLong(anchor, 16));
        Map<Long, Function> functions = new TreeMap<>();
        FunctionManager manager = currentProgram.getFunctionManager();
        for (Address entry : entries) {
            Function existing = manager.getFunctionContaining(entry);
            if (existing != null) {
                long key = existing.getEntryPoint().getOffset();
                if (!functions.containsKey(key)) functions.put(key, existing);
                continue;
            }
            try {
                CreateFunctionCmd command = new CreateFunctionCmd(entry);
                if (command.applyTo(currentProgram, monitor)) {
                    Function created = manager.getFunctionAt(entry);
                    if (created != null) functions.put(created.getEntryPoint().getOffset(), created);
                }
            } catch (Exception e) {
                // Skip entries that are not valid function starts.
            }
        }
        println("created/found " + functions.size() + " functions");

        PrintWriter index = new PrintWriter(new File(outDir, "index.txt"), "UTF-8");
        for (Function function : functions.values()) {
            boolean containsAnchor = false;
            for (long anchor : anchorsSet) {
                Address a = space.getAddress(Long.toHexString(anchor));
                if (function.getBody().contains(a)) { containsAnchor = true; break; }
            }
            if (!containsAnchor) continue;
            DecompileResults result = decompiler.decompileFunction(function, 120, monitor);
            String c = result != null && result.getDecompiledFunction() != null
                ? result.getDecompiledFunction().getC() : "<decompilation failed>";
            String file = String.format("%s_%s.c", function.getEntryPoint(),
                function.getName().replaceAll("[^A-Za-z0-9_.-]", "_"));
            try (PrintWriter writer = new PrintWriter(new File(outDir, file), "UTF-8")) {
                writer.println("// function: " + function.getName() + " @ " + function.getEntryPoint());
                writer.println("// callers:");
                for (Function caller : function.getCallingFunctions(monitor)) {
                    writer.println("//   " + caller.getName() + " @ " + caller.getEntryPoint());
                }
                // Show every string-like RIP-relative target referenced by the function body.
                InstructionIterator instructions = currentProgram.getListing().getInstructions(function.getBody(), true);
                Set<String> strings = new TreeSet<>();
                while (instructions.hasNext()) {
                    Instruction instruction = instructions.next();
                    for (ghidra.program.model.symbol.Reference reference : instruction.getReferencesFrom()) {
                        Address to = reference.getToAddress();
                        String value = readCString(to, 200);
                        if (value.length() >= 4 && value.chars().anyMatch(Character::isLetter)) {
                            strings.add(to + " = " + value);
                        }
                    }
                }
                for (String value : strings) writer.println("// STRING " + value);
                writer.println(c);
            }
            index.println(function.getEntryPoint() + " " + function.getName() + " -> " + file);
        }
        index.close();
        println("wrote auth functions to " + outDir);
    }
}
