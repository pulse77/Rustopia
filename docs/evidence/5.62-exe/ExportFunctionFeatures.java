// SPDX-License-Identifier: MIT
// Writes one JSON object per function (JSON Lines) describing what the
// function references, for match_functions.py. Run it once on the Android
// program and once on the Windows dump program. Read-only.
//
// Per function: entry, full name, size, callers, callees (entries, or "ext:name"
// for imports/externals), referenced strings, rare-looking scalar constants,
// and 4/8-byte printable immediates (MSVC builds short strings inline).
//@category GrowtopiaRewrite
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Data;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.FunctionIterator;
import ghidra.program.model.listing.Instruction;
import ghidra.program.model.listing.InstructionIterator;
import ghidra.program.model.scalar.Scalar;
import ghidra.program.model.symbol.Reference;

import java.io.File;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;
import java.util.LinkedHashSet;
import java.util.Set;

public class ExportFunctionFeatures extends GhidraScript {

    private static final int MAX_ITEMS = 200;

    @Override
    public void run() throws Exception {
        File out = getScriptArgs().length > 0 ? new File(getScriptArgs()[0]) : askFile("Save function features (.jsonl)", "Save");
        int count = 0;
        try (PrintWriter writer = new PrintWriter(out, StandardCharsets.UTF_8)) {
            writer.printf("{\"program\":%s,\"image_base\":\"0x%x\",\"language\":%s}%n",
                quote(currentProgram.getName()), currentProgram.getImageBase().getOffset(),
                quote(currentProgram.getLanguageID().getIdAsString()));
            FunctionIterator functions = currentProgram.getFunctionManager().getFunctions(true);
            monitor.initialize(currentProgram.getFunctionManager().getFunctionCount());
            while (functions.hasNext()) {
                monitor.checkCancelled();
                monitor.incrementProgress(1);
                Function function = functions.next();
                if (function.isExternal() || function.isThunk()) {
                    continue;
                }
                writer.println(describe(function));
                count++;
            }
        }
        println("Wrote " + count + " functions to " + out);
    }

    private String describe(Function function) {
        Set<String> callees = new LinkedHashSet<>();
        for (Function callee : function.getCalledFunctions(monitor)) {
            Function real = callee.isThunk() ? callee.getThunkedFunction(true) : callee;
            if (real == null) {
                continue;
            }
            callees.add(real.isExternal() ? "ext:" + real.getName() : hex(real.getEntryPoint()));
        }
        Set<String> strings = new LinkedHashSet<>();
        Set<String> constants = new LinkedHashSet<>();
        Set<String> inline = new LinkedHashSet<>();
        InstructionIterator instructions = currentProgram.getListing().getInstructions(function.getBody(), true);
        while (instructions.hasNext()) {
            Instruction instruction = instructions.next();
            for (Reference reference : instruction.getReferencesFrom()) {
                if (strings.size() >= MAX_ITEMS) {
                    break;
                }
                Data data = getDataAt(reference.getToAddress());
                String value = null;
                if (data != null && data.hasStringValue() && data.getValue() != null) {
                    value = data.getValue().toString();
                } else if (data == null || !data.isDefined()) {
                    value = rawCString(reference.getToAddress());   // string not defined by analysis
                }
                if (value != null && value.length() >= 4) {
                    strings.add(value);
                }
            }
            for (int op = 0; op < instruction.getNumOperands(); op++) {
                for (Object object : instruction.getOpObjects(op)) {
                    if (!(object instanceof Scalar)) {
                        continue;
                    }
                    Scalar scalar = (Scalar) object;
                    long value = scalar.getUnsignedValue();
                    String text = printable(value, scalar.bitLength());
                    if (text != null && inline.size() < MAX_ITEMS) {
                        inline.add(text);
                    }
                    if (value >= 0x100 && value <= 0xffffffffL && constants.size() < MAX_ITEMS
                            && currentProgram.getMemory().getBlock(toAddr(value)) == null) {
                        constants.add(Long.toString(value));
                    }
                }
            }
        }
        StringBuilder json = new StringBuilder();
        json.append("{\"entry\":").append(quote(hex(function.getEntryPoint())));
        json.append(",\"name\":").append(quote(function.getName(true)));
        json.append(",\"default_name\":").append(function.getName().startsWith("FUN_"));
        json.append(",\"size\":").append(function.getBody().getNumAddresses());
        json.append(",\"callers\":").append(function.getCallingFunctions(monitor).size());
        json.append(",\"callees\":").append(array(callees));
        json.append(",\"strings\":").append(array(strings));
        json.append(",\"constants\":").append(array(constants));
        json.append(",\"inline\":").append(array(inline));
        return json.append('}').toString();
    }

    /** NUL-terminated printable ASCII at an address (6..256 chars), or null. */
    private String rawCString(Address address) {
        if (currentProgram.getMemory().getBlock(address) == null
                || currentProgram.getMemory().getBlock(address).isExecute()) {
            return null;
        }
        byte[] bytes = new byte[256];
        int read;
        try {
            read = currentProgram.getMemory().getBytes(address, bytes);
        } catch (Exception e) {
            return null;
        }
        StringBuilder text = new StringBuilder();
        for (int i = 0; i < read; i++) {
            int b = bytes[i] & 0xff;
            if (b == 0) {
                return text.length() >= 6 ? text.toString() : null;
            }
            if (b < 0x20 || b > 0x7e) {
                return null;
            }
            text.append((char) b);
        }
        return null;
    }

    /** Printable ASCII text of a 4- or 8-byte immediate (little endian), or null. */
    private static String printable(long value, int bits) {
        if (bits != 32 && bits != 64) {
            return null;
        }
        StringBuilder text = new StringBuilder();
        for (int i = 0; i < bits / 8; i++) {
            int b = (int) ((value >>> (8 * i)) & 0xff);
            if (b == 0) {
                break;
            }
            if (b < 0x20 || b > 0x7e) {
                return null;
            }
            text.append((char) b);
        }
        return text.length() >= 4 ? text.toString() : null;
    }

    private static String hex(Address address) {
        return "0x" + Long.toHexString(address.getOffset());
    }

    private static String array(Set<String> values) {
        StringBuilder json = new StringBuilder("[");
        for (String value : values) {
            if (json.length() > 1) {
                json.append(',');
            }
            json.append(quote(value));
        }
        return json.append(']').toString();
    }

    private static String quote(String value) {
        StringBuilder json = new StringBuilder("\"");
        for (char c : value.toCharArray()) {
            switch (c) {
                case '"': json.append("\\\""); break;
                case '\\': json.append("\\\\"); break;
                case '\n': json.append("\\n"); break;
                case '\r': json.append("\\r"); break;
                case '\t': json.append("\\t"); break;
                default:
                    if (c < 0x20) {
                        json.append(String.format("\\u%04x", (int) c));
                    } else {
                        json.append(c);
                    }
            }
        }
        return json.append('"').toString();
    }
}
