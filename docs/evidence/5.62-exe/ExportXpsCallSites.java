// SPDX-License-Identifier: MIT
// Writes every direct call/jump from .text into a protector .xps section, as
// disassembled by Ghidra, for emulate_xps_stubs.py. Using Ghidra's instructions
// avoids the false positives of a raw byte scan for E8/E9.
// Columns: callsite, mnemonic, target, instruction length, containing function.
// Read-only: changes nothing in the program.
//@category GrowtopiaRewrite
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.address.AddressSet;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.Instruction;
import ghidra.program.model.listing.InstructionIterator;
import ghidra.program.model.mem.Memory;
import ghidra.program.model.mem.MemoryBlock;

import java.io.File;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;

public class ExportXpsCallSites extends GhidraScript {

    @Override
    public void run() throws Exception {
        Memory memory = currentProgram.getMemory();
        MemoryBlock text = memory.getBlock(".text");
        List<MemoryBlock> xps = new ArrayList<>();
        for (MemoryBlock block : memory.getBlocks()) {
            if (block.getName().startsWith(".xps") && block.isExecute()) {
                xps.add(block);
            }
        }
        if (text == null || xps.isEmpty()) {
            throw new IllegalStateException("Program has no .text or no executable .xps section");
        }
        File out = getScriptArgs().length > 0 ? new File(getScriptArgs()[0])
            : askFile("Save protector call sites (xps-callsites.tsv)", "Save");
        int written = 0;
        try (PrintWriter writer = new PrintWriter(out, StandardCharsets.UTF_8)) {
            writer.printf("# image_base=0x%x program=%s%n", currentProgram.getImageBase().getOffset(),
                currentProgram.getName());
            writer.println("#callsite\tmnemonic\ttarget\tlength\tfunction");
            InstructionIterator instructions =
                currentProgram.getListing().getInstructions(new AddressSet(text.getStart(), text.getEnd()), true);
            while (instructions.hasNext()) {
                monitor.checkCancelled();
                Instruction instruction = instructions.next();
                for (Address flow : instruction.getFlows()) {
                    MemoryBlock block = memory.getBlock(flow);
                    if (block == null || !xps.contains(block)) {
                        continue;
                    }
                    Function function = getFunctionContaining(instruction.getAddress());
                    writer.printf("0x%x\t%s\t0x%x\t%d\t%s%n", instruction.getAddress().getOffset(),
                        instruction.getMnemonicString(), flow.getOffset(), instruction.getLength(),
                        function == null ? "" : "0x" + Long.toHexString(function.getEntryPoint().getOffset()));
                    written++;
                }
            }
        }
        println("Wrote " + written + " call sites into .xps to " + out);
    }
}
