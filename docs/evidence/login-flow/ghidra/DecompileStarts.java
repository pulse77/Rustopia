// Decompile explicitly identified Growtopia 5.59 function entries.
import java.io.File;
import java.io.PrintWriter;
import java.util.*;

import ghidra.app.cmd.disassemble.DisassembleCommand;
import ghidra.app.cmd.function.CreateFunctionCmd;
import ghidra.app.decompiler.*;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.*;
import ghidra.program.model.listing.*;

public class DecompileStarts extends GhidraScript {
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

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        File outDir = new File(args[0]);
        outDir.mkdirs();
        AddressSpace space = currentProgram.getAddressFactory().getDefaultAddressSpace();
        List<Address> starts = new ArrayList<>();
        for (int i = 1; i < args.length; i++) {
            starts.add(space.getAddress(args[i]));
        }
        long min = Long.MAX_VALUE, max = 0;
        for (int i = 1; i < args.length; i++) {
            long value = Long.parseLong(args[i], 16);
            min = Math.min(min, value);
            max = Math.max(max, value);
        }
        Address rangeStart = space.getAddress(Long.toHexString(min));
        Address rangeEnd = space.getAddress(Long.toHexString(max + 0x1000));
        // Disassemble each entry independently; a single linear pass can derail on data.
        for (Address start : starts) {
            Address stop = start.add(0x2000);
            DisassembleCommand disassemble = new DisassembleCommand(start, new AddressSet(start, stop), false);
            disassemble.applyTo(currentProgram, monitor);
        }
        println("disassembled " + starts.size() + " entry ranges");

        DecompInterface decompiler = new DecompInterface();
        decompiler.toggleCCode(true);
        decompiler.toggleSyntaxTree(false);
        decompiler.setSimplificationStyle("decompile");
        decompiler.openProgram(currentProgram);
        FunctionManager manager = currentProgram.getFunctionManager();
        PrintWriter index = new PrintWriter(new File(outDir, "index.txt"), "UTF-8");
        for (Address start : starts) {
            Function function = manager.getFunctionAt(start);
            if (function == null) {
                try {
                    CreateFunctionCmd command = new CreateFunctionCmd(start);
                    command.applyTo(currentProgram, monitor);
                    function = manager.getFunctionAt(start);
                } catch (Exception e) {
                    println("create failed at " + start + ": " + e.getMessage());
                }
            }
            if (function == null) {
                index.println(start + " <no function>");
                continue;
            }
            DecompileResults result = decompiler.decompileFunction(function, 180, monitor);
            String c = result != null && result.getDecompiledFunction() != null
                ? result.getDecompiledFunction().getC() : "<decompilation failed>";
            String file = String.format("%s_%s.c", start, function.getName().replaceAll("[^A-Za-z0-9_.-]", "_"));
            try (PrintWriter writer = new PrintWriter(new File(outDir, file), "UTF-8")) {
                writer.println("// function: " + function.getName() + " @ " + start);
                writer.println("// callers:");
                for (Function caller : function.getCallingFunctions(monitor)) {
                    writer.println("//   " + caller.getName() + " @ " + caller.getEntryPoint());
                }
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
            index.println(start + " " + function.getName() + " body=" + function.getBody().getNumAddresses() + " -> " + file);
        }
        index.close();
        println("decompiled " + starts.size() + " entries");
    }
}
