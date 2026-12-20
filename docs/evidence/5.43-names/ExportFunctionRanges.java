// SPDX-License-Identifier: MIT
// Writes one JSON object per function (JSON Lines): entry, full name, whether
// the name is a default FUN_ name, thunk target, and the body's address ranges.
// Read-only and fast; function_features.py derives calls, strings, constants
// and code hashes from the image bytes. (ExportFunctionFeatures.java does the
// same inside Ghidra but managed about 5 functions/s on the 5.63 dump.)
//
// Script argument or file prompt: output .jsonl path.
//@category GrowtopiaRewrite
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.AddressRange;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.FunctionIterator;

import java.io.BufferedWriter;
import java.io.File;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;

public class ExportFunctionRanges extends GhidraScript {

    @Override
    public void run() throws Exception {
        File out = getScriptArgs().length > 0 ? new File(getScriptArgs()[0])
            : askFile("Save function ranges (.jsonl)", "Save");
        int count = 0;
        try (BufferedWriter writer = Files.newBufferedWriter(out.toPath(), StandardCharsets.UTF_8)) {
            writer.write(String.format("{\"program\":%s,\"image_base\":\"0x%x\",\"language\":%s}%n",
                quote(currentProgram.getName()), currentProgram.getImageBase().getOffset(),
                quote(currentProgram.getLanguageID().getIdAsString())));
            FunctionIterator functions = currentProgram.getFunctionManager().getFunctions(true);
            while (functions.hasNext()) {
                monitor.checkCancelled();
                Function function = functions.next();
                if (function.isExternal()) {
                    continue;
                }
                StringBuilder json = new StringBuilder();
                json.append("{\"entry\":\"0x").append(Long.toHexString(function.getEntryPoint().getOffset()));
                json.append("\",\"name\":").append(quote(function.getName(true)));
                json.append(",\"default_name\":").append(function.getName().startsWith("FUN_"));
                if (function.isThunk()) {
                    Function target = function.getThunkedFunction(true);
                    if (target != null) {
                        json.append(",\"thunk\":").append(target.isExternal()
                            ? quote("ext:" + target.getName())
                            : quote("0x" + Long.toHexString(target.getEntryPoint().getOffset())));
                    }
                }
                json.append(",\"ranges\":[");
                boolean first = true;
                for (AddressRange range : function.getBody().getAddressRanges()) {
                    json.append(first ? "" : ",").append("[").append(range.getMinAddress().getOffset())
                        .append(",").append(range.getMaxAddress().getOffset() + 1).append("]");
                    first = false;
                }
                json.append("]}\n");
                writer.write(json.toString());
                count++;
            }
        }
        println("Wrote " + count + " functions to " + out);
    }

    private static String quote(String value) {
        StringBuilder json = new StringBuilder("\"");
        for (char c : value.toCharArray()) {
            switch (c) {
                case '"': json.append("\\\""); break;
                case '\\': json.append("\\\\"); break;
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
