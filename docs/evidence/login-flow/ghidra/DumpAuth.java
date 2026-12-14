// Dump decompilation and string references for Growtopia 5.59 auth evidence.
// Analysis helper only; reads the open program and writes text output.
import java.io.File;
import java.io.PrintWriter;
import java.util.*;

import ghidra.app.decompiler.*;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.address.AddressSpace;
import ghidra.program.model.data.StringDataInstance;
import ghidra.program.model.listing.*;
import ghidra.program.model.symbol.*;

public class DumpAuth extends GhidraScript {
    private String[] targets = {
        "141d68378", // Get external tokens.
        "141d68390", // Request login token.
        "141d683a8", // app key
        "141d683d0", // ?valKey=
        "141d683e0", // Request linking account.
        "141d68400", // Validate token.
        "141d68410", // refreshToken={}&clientData={}
        "141d68430", // {}://{}/{}?valKey={}
        "141d68470", // Send native token.
        "141d684a0", // {}://{}/{}?code={}&token={}
        "141d67fb0", // loginurl|beta.growtopiagame.com
        "141d680c0", // www.growtopia2.com
        "141d680d8", // /growtopia/server_data.php
        "141d681a0", // /player/login/dashboard
        "141d681b8", // checktoken
        "141d681c8", // player/growid/checktoken
        "141d6818c", // server
        "141d68194", // maint
        "141d68228", // beta_loginurl
        "141d685f8", // request_token
        "141d68608", // Get request_token, retry login
        "141d67e88", // Get web front, retry login
        "141d67be8", // RequestWebLoginServer
        "141d6a098", // Got fail to parse  server response for login
        "141d6a1b0", // Got failed status for login
        "141d6a1d8", // Got failed status for login with message: {}
        "141d6a138", // token
        "141d6a140", // One of mandatory field missed in response
        "141d6a170", // accountType
        "141d6a180", // accountAge
        "141d6a190", // unlinked
        "141d6a19c", // failed
        "141d6a1a8", // message
        "141d6a330", // apple.com
        "141d6a358", // During native login error occurred. Code -1.
        "141d6a388", // During native login error occurred
        "141d5bdf8", // ltoken|
        "141d5be08", // adc|
        "141d5bbd0", // token|
        "141d5bbd8", // UUIDToken|
        "141d5b8e8", // IsUseUbiconnect
        "141d5b920", // LoginAccountAgeType
        "141d68638", // captcha message
        "141d685a8", // reuest_captcha
        "141d685e8", // set_url
        "141d685f0", // label|
        "141d685b8", // url|
        "141d685c0", // silentRequest|
        "141d685d0"  // &showCaptcha=false
    };

    private String readString(Address address) {
        Data data = currentProgram.getListing().getDataAt(address);
        if (data == null) {
            return "";
        }
        StringDataInstance instance = StringDataInstance.getStringDataInstance(data);
        if (instance == null) {
            return "";
        }
        String value = instance.getStringValue();
        return value == null ? "" : value;
    }

    private String functionName(Function f) {
        return f == null ? "<none>" : (f.getName() + " @ " + f.getEntryPoint());
    }

    private String referencedStrings(Function f) {
        StringBuilder builder = new StringBuilder();
        Set<String> seen = new TreeSet<>();
        InstructionIterator instructions = currentProgram.getListing().getInstructions(f.getBody(), true);
        while (instructions.hasNext()) {
            Instruction instruction = instructions.next();
            for (Reference reference : instruction.getReferencesFrom()) {
                Address to = reference.getToAddress();
                String value = readString(to);
                if (!value.isEmpty()) {
                    seen.add(to + " = " + value.replace("\n", "\\n").replace("\r", "\\r"));
                }
            }
        }
        for (String value : seen) {
            builder.append("// STRING ").append(value).append('\n');
        }
        return builder.toString();
    }

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        File outDir = new File(args.length > 0 ? args[0] : ".");
        outDir.mkdirs();
        DecompInterface decompiler = new DecompInterface();
        decompiler.toggleCCode(true);
        decompiler.toggleSyntaxTree(false);
        decompiler.setSimplificationStyle("decompile");
        if (!decompiler.openProgram(currentProgram)) {
            throw new RuntimeException("decompiler could not open program");
        }
        Map<Long, String> dumped = new TreeMap<>();
        ReferenceManager references = currentProgram.getReferenceManager();
        FunctionManager functions = currentProgram.getFunctionManager();
        AddressSpace space = currentProgram.getAddressFactory().getDefaultAddressSpace();
        StringBuilder index = new StringBuilder();
        index.append("functions=").append(currentProgram.getFunctionManager().getFunctionCount()).append('\n');
        for (String probe : new String[]{"140a08ea0","141d67e68","141d680e3"}) {
            Address pa = currentProgram.getAddressFactory().getDefaultAddressSpace().getAddress(probe);
            Function pf = currentProgram.getFunctionManager().getFunctionAt(pa);
            Function pc = currentProgram.getFunctionManager().getFunctionContaining(pa);
            int pcnt = 0;
            ReferenceIterator pri = currentProgram.getReferenceManager().getReferencesTo(pa);
            while (pri.hasNext()) { pri.next(); pcnt++; }
            index.append("PROBE ").append(probe).append(" functionAt=").append(pf != null)
                 .append(" containing=").append(pc == null ? "none" : pc.getName()+"@"+pc.getEntryPoint())
                 .append(" refs=").append(pcnt).append('\n');
        }
        String[] codeProbes = {
            "14107efee","14107f0bb","14107a90f","14107bf88","1410780db","141092a1c",
            "140dbef5f","140dc3c96","140dbf759","14107c53d","14107ce27","14107cf62",
            "14107d30a","14107b15e","1410940e2","14109271b","14109308d","141079f3c"
        };
        for (String probe : codeProbes) {
            Address pa = currentProgram.getAddressFactory().getDefaultAddressSpace().getAddress(probe);
            Function pc = currentProgram.getFunctionManager().getFunctionContaining(pa);
            Instruction ins = currentProgram.getListing().getInstructionContaining(pa);
            index.append("CODEPROBE ").append(probe)
                 .append(" ins=").append(ins == null ? "none" : ins.toString())
                 .append(" in=").append(pc == null ? "none" : pc.getName()+"@"+pc.getEntryPoint())
                 .append('\n');
        }
        for (ghidra.program.model.mem.MemoryBlock block : currentProgram.getMemory().getBlocks()) {
            index.append("BLOCK ").append(block.getName()).append(' ')
                 .append(block.getStart()).append('-').append(block.getEnd())
                 .append(" init=").append(block.isInitialized()).append('\n');
        }
        index.append("program=").append(currentProgram.getName())
             .append("\nimage_base=").append(currentProgram.getImageBase())
             .append("\ntargets=").append(targets.length).append('\n');
        for (String target : targets) {
            Address address = space.getAddress(target);
            String value = readString(address);
            ReferenceIterator refs = references.getReferencesTo(address);
            List<Reference> refList = new ArrayList<>();
            while (refs.hasNext()) {
                refList.add(refs.next());
            }
            index.append("\nTARGET ").append(address).append(' ').append(value.replace("\n","\\n")).append('\n');
            try {
                byte[] raw = new byte[16];
                int n = currentProgram.getMemory().getBytes(address, raw);
                StringBuilder hex = new StringBuilder();
                for (int i = 0; i < n; i++) hex.append(String.format("%02x", raw[i]));
                index.append("  bytes: ").append(hex).append('\n');
            } catch (Exception e) {
                index.append("  bytes-error: ").append(e.getMessage()).append('\n');
            }
            ghidra.program.model.mem.MemoryBlock mb = currentProgram.getMemory().getBlock(address);
            index.append("  block: ").append(mb == null ? "<none>" : mb.getName()).append('\n');
            if (refList.isEmpty()) {
                index.append("  references: none\n");
                continue;
            }
            for (Reference reference : refList) {
                Address from = reference.getFromAddress();
                Function function = functions.getFunctionContaining(from);
                index.append("  ref ").append(from).append(" type=").append(reference.getReferenceType())
                     .append(" in ").append(functionName(function)).append('\n');
                if (function == null) {
                    continue;
                }
                long key = function.getEntryPoint().getOffset();
                if (dumped.containsKey(key)) {
                    index.append("    (already dumped) ").append(dumped.get(key)).append('\n');
                    continue;
                }
                DecompileResults result = decompiler.decompileFunction(function, 90, monitor);
                String c = result != null && result.getDecompiledFunction() != null
                    ? result.getDecompiledFunction().getC() : "<decompilation failed>";
                String file = String.format("%s_%s.c", function.getEntryPoint(),
                    function.getName().replaceAll("[^A-Za-z0-9_.-]", "_"));
                try (PrintWriter writer = new PrintWriter(new File(outDir, file), "UTF-8")) {
                    writer.println("// function: " + functionName(function));
                    writer.println("// callers:");
                    for (Function caller : function.getCallingFunctions(monitor)) {
                        writer.println("//   " + functionName(caller));
                    }
                    writer.println("// callees:");
                    for (Function callee : function.getCalledFunctions(monitor)) {
                        writer.println("//   " + functionName(callee));
                    }
                    writer.println(referencedStrings(function));
                    writer.println(c);
                }
                dumped.put(key, file);
                index.append("    -> ").append(file).append('\n');
            }
        }
        try (PrintWriter writer = new PrintWriter(new File(outDir, "index.txt"), "UTF-8")) {
            writer.print(index);
        }
        println("DumpAuth wrote " + dumped.size() + " functions to " + outDir);
    }
}
