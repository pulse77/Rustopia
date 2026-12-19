# Growtopia 5.43 (Windows x64) with its PDB in Ghidra

This guide is complete on its own. Follow it from top to bottom. It loads the Growtopia 5.43 x64
client into Ghidra together with its own debug symbols (`GT_x64_Release.pdb`). The result is
decompiled code with the real function names, class layouts, field names and enums.

The shipped `Growtopia.exe` is packed: its code is encrypted on disk and exists only in memory
while the game runs. So the steps are:

1. Run the game once and dump its memory.
2. Turn the dump into a PE file that contains the decrypted program.
3. Import that file into Ghidra.
4. Load the PDB onto it.

Tested on Windows 11, 16 GB RAM, Ghidra 12.1.4, ProcDump 12.01, Python 3.

Every value in this guide (hashes, addresses, sizes) is from the tested run. If your value
differs where the guide says "make sure", stop and find out why before you continue.

## Contents

- [What you need](#what-you-need)
- [Step 1: Download the files](#step-1-download-the-files)
- [Step 2: Make the work folder and copy the scripts](#step-2-make-the-work-folder-and-copy-the-scripts)
- [Step 3: Give Ghidra more memory](#step-3-give-ghidra-more-memory)
- [Step 4: Install the game](#step-4-install-the-game)
- [Step 5: Dump the running game](#step-5-dump-the-running-game)
- [Step 6: Turn the dump into an image](#step-6-turn-the-dump-into-an-image)
- [Step 7: Turn the image into a PE file](#step-7-turn-the-image-into-a-pe-file)
- [Step 8: Make a Ghidra project](#step-8-make-a-ghidra-project)
- [Step 9: Import the PE file](#step-9-import-the-pe-file)
- [Step 10: Load the PDB](#step-10-load-the-pdb)
- [Step 11: Analyze and check](#step-11-analyze-and-check)
- [Why the EXE and the PDB match](#why-the-exe-and-the-pdb-match)
- [Known limits](#known-limits)
- [Script 1: inspect_runtime_dump.py](#script-1-inspect_runtime_dumppy)
- [Script 2: make_loadable_pe.py](#script-2-make_loadable_pepy)

## What you need

| Item | Where to get it |
| --- | --- |
| Windows 10 or 11, 64-bit, at least 16 GB RAM, about 2 GB free disk | |
| Ghidra 12.x | <https://github.com/NationalSecurityAgency/ghidra/releases> |
| A 64-bit JDK 21, for Ghidra | <https://adoptium.net/> (Temurin 21) |
| Python 3 | <https://www.python.org/downloads/> (select "Add python.exe to PATH" in the installer) |
| ProcDump | <https://learn.microsoft.com/sysinternals/downloads/procdump> |
| `GrowtopiaInstaller.exe` 5.43 | <https://archive.org/download/growtopia-5-43-windows> |
| `inspect_runtime_dump.py` | In this folder, and as [Script 1](#script-1-inspect_runtime_dumppy) at the end of this guide |
| `make_loadable_pe.py` | In this folder, and as [Script 2](#script-2-make_loadable_pepy) at the end of this guide |

Keep the game files, the dump and the files made from it private. Do not publish them.

## Step 1: Download the files

1. Open <https://archive.org/download/growtopia-5-43-windows>.
2. Download `GrowtopiaInstaller.exe` (277 MB) to your **Downloads** folder.

   The installer contains both `Growtopia.exe` and `GT_x64_Release.pdb`. You do not need the
   separate `.exe`, `.pdb`, x86 or torrent files from that page.
3. Download ProcDump from the Microsoft link above. Extract the zip to
   `%USERPROFILE%\Downloads\Procdump`, so that this file exists:
   `%USERPROFILE%\Downloads\Procdump\procdump64.exe`.
4. Open **PowerShell** (normal, not administrator). Check the installer:

   ```powershell
   Get-FileHash "$env:USERPROFILE\Downloads\GrowtopiaInstaller.exe" -Algorithm MD5
   Get-AuthenticodeSignature "$env:USERPROFILE\Downloads\GrowtopiaInstaller.exe" | Format-List Status, SignerCertificate
   ```

5. Make sure that:
   - the MD5 is `10FDBBD954117EAAE3992DBFA65C252E`;
   - `Status` is `Valid`;
   - the signer is `CN=UBISOFT ENTERTAINMENT INC., O=UBISOFT ENTERTAINMENT INC., L=San Francisco, S=California, C=US`.

## Step 2: Make the work folder and copy the scripts

1. In PowerShell, make the folders:

   ```powershell
   New-Item -ItemType Directory -Force "$env:USERPROFILE\GT543" | Out-Null
   New-Item -ItemType Directory -Force "$env:LOCALAPPDATA\GT543\runtime" | Out-Null
   ```

2. Copy the two scripts to `%USERPROFILE%\GT543`. Use **A** or **B**.

   **A. You have this guide as a folder** (for example, from a zip). It contains
   `README.md`, `inspect_runtime_dump.py` and `make_loadable_pe.py`.
   1. Extract the zip.
   2. Open the extracted folder in File Explorer. Click the address bar, type `powershell`,
      and press **Enter**. A PowerShell window opens in that folder.
   3. Paste and run:

      ```powershell
      Copy-Item .\inspect_runtime_dump.py, .\make_loadable_pe.py "$env:USERPROFILE\GT543\"
      ```

   **B. You have only this text.**
   1. Open Notepad. Paste all of [Script 1](#script-1-inspect_runtime_dumppy). Save it as
      `%USERPROFILE%\GT543\inspect_runtime_dump.py`. In the Save dialog, set **Save as type**
      to **All files** so Notepad does not add `.txt`.
   2. Open Notepad again. Paste all of [Script 2](#script-2-make_loadable_pepy). Save it as
      `%USERPROFILE%\GT543\make_loadable_pe.py`, also with **All files**.
3. Make sure that both files exist:

   ```powershell
   Test-Path "$env:USERPROFILE\GT543\inspect_runtime_dump.py", "$env:USERPROFILE\GT543\make_loadable_pe.py"
   ```

   Both lines must say `True`.

## Step 3: Give Ghidra more memory

The PDB has about 759,000 types. Ghidra's default memory (a quarter of your RAM) is too small.

1. Close Ghidra if it is open.
2. Go to the Ghidra folder, for example `ghidra_12.1.4_PUBLIC`.
3. Right-click `ghidraRun.bat` and select **Edit** (or open it with Notepad).

   The memory setting for the Ghidra window is in `ghidraRun.bat`, not in
   `support\launch.properties`.
4. Find this line (line 24 in Ghidra 12.1.4):

   ```bat
   set MAXMEM_DEFAULT=
   ```

5. Change it to:

   ```bat
   set MAXMEM_DEFAULT=10G
   ```

   With 16 GB RAM, do not go higher than 10G. With 32 GB RAM, you can use 20G.
6. Save the file.

## Step 4: Install the game

1. Double-click `GrowtopiaInstaller.exe`.
2. In the User Account Control prompt, make sure that **Verified publisher** is
   **Ubisoft Entertainment Inc.** Click **Yes**.
3. Install to any folder. Write down the install folder.
4. In PowerShell, check the installed files. Replace `<install folder>` with your folder:

   ```powershell
   Get-FileHash "<install folder>\Growtopia.exe", "<install folder>\GT_x64_Release.pdb" -Algorithm MD5
   ```

5. Make sure that:
   - `Growtopia.exe` has MD5 `84F92F861457AF237F1B82893B944240` (22,908,600 bytes);
   - `GT_x64_Release.pdb` has MD5 `1F332D667A81269523C5A172A86D3511` (269,537,280 bytes).

## Step 5: Dump the running game

1. Start `Growtopia.exe` from the install folder.
2. Wait until the title screen is visible. Do not log in.
3. Open **PowerShell as administrator**: press Start, type `PowerShell`, right-click
   **Windows PowerShell**, select **Run as administrator**, click **Yes**.

   A normal PowerShell can fail with `Access is denied (0x00000005)` when the game runs with
   administrator rights.
4. Paste and run:

   ```powershell
   & "$env:USERPROFILE\Downloads\Procdump\procdump64.exe" -accepteula -ma (Get-Process Growtopia).Id "$env:LOCALAPPDATA\GT543\runtime\growtopia-5.43.dmp"
   ```

5. Make sure that the output ends like this (times and sizes can differ a little):

   ```text
   Dump 1 writing: Estimated dump file size is 603 MB.
   Dump 1 complete: 603 MB written in 2.5 seconds
   Dump count reached.
   ```

6. Close the game.

## Step 6: Turn the dump into an image

This copies the `Growtopia.exe` part of the dump into one file, laid out exactly as it was in
memory.

1. In the same **administrator** PowerShell, paste and run:

   ```powershell
   python -I "$env:USERPROFILE\GT543\inspect_runtime_dump.py" "$env:LOCALAPPDATA\GT543\runtime\growtopia-5.43.dmp" --output "$env:LOCALAPPDATA\GT543\runtime\image"
   ```

   If the `image` folder already exists from an earlier try, delete it first. The script refuses
   to overwrite it.
2. The script prints a report. Make sure that:
   - `"runtime_base": "0x140000000"`;
   - `"module_size": 72413184`;
   - `"missing_module_ranges": []`;
   - the `.text` section has `"virtual_size": 31255224`, `"raw_size_in_recorded_header": 0`
     and a `nonzero_bytes` value of about 27 million (tested: `27250720`);
   - the `.text` `prefix_hex` starts with `48895c240855488dac24`. That is real x64 code
     (`mov [rsp+8], rbx; push rbp; …`), so the code is decrypted.
3. The image is now in this file:
   `%LOCALAPPDATA%\GT543\runtime\image\growtopia-mapped-image.bin` (72,413,184 bytes).

## Step 7: Turn the image into a PE file

The image still has the PE header of the packed file on disk. That header says that `.text`,
`.rdata` and `.data` have 0 bytes in the file. Ghidra would load those sections empty. This step
writes a copy whose header points every section at its real data. No other bytes change.

1. In the same PowerShell, paste and run:

   ```powershell
   python -I "$env:USERPROFILE\GT543\make_loadable_pe.py" "$env:LOCALAPPDATA\GT543\runtime\image\growtopia-mapped-image.bin" "$env:LOCALAPPDATA\GT543\runtime\Growtopia-5.43-dumped.exe"
   ```

2. Make sure that the output looks like this:

   ```text
   Image base:        0x140000000
   Section alignment: 0x1000 (file alignment was 0x200)
   Security directory cleared (was offset 0x15d5400, size 0x3ab8)
   Section  RVA        VSize      Old raw (offset/size)  New raw (offset/size)
   .text    0x1000     0x1dceab8  0x0       /0x0         0x1000    /0x1dceab8
   .rdata   0x1dd0000  0x62da88   0x0       /0x0         0x1dd0000 /0x62da88
   .data    0x23fe000  0x32aa3c   0x0       /0x0         0x23fe000 /0x32aa3c
   .pdata   0x2729000  0x137628   0x0       /0x0         0x2729000 /0x137628
   minATL   0x2861000  0x18       0x0       /0x0         0x2861000 /0x18
   _RDATA   0x2862000  0x30       0x0       /0x0         0x2862000 /0x30
   .xps0    0x2863000  0x6d4789   0x0       /0x0         0x2863000 /0x6d4789
   .xps1    0x2f38000  0x160      0x400     /0x200       0x2f38000 /0x160
   .xps2    0x2f39000  0x15ccaf8  0x600     /0x15ccc00   0x2f39000 /0x15ccaf8
   .rsrc    0x4506000  0x8025     0x15cd200 /0x8200      0x4506000 /0x8025
   Output:            ...\GT543\runtime\Growtopia-5.43-dumped.exe
   Output SHA-256:    d8d46fdfd67458c5c67b00de49480069e3f96e444ead794009a23c387ce4648e
   ```

   The SHA-256 matches only if your dump is identical to the tested one. A different value is
   normal if the game ran in a different state; the section rows must still match.
3. The PE file is now in this file:
   `%LOCALAPPDATA%\GT543\runtime\Growtopia-5.43-dumped.exe` (72,413,184 bytes).

   Do not run this file. It is only for analysis.

## Step 8: Make a Ghidra project

1. Start Ghidra with `ghidraRun.bat`.
2. Select **File > New Project**.
3. Select **Non-Shared Project**. Click **Next**.
4. Select a folder for the project, for example `%USERPROFILE%\GT543`.
5. Type a name, for example `Growtopia543`. Click **Finish**.

## Step 9: Import the PE file

1. In the Ghidra project window, select **File > Import File**.
2. Select `%LOCALAPPDATA%\GT543\runtime\Growtopia-5.43-dumped.exe`. Click
   **Select File To Import**.
3. Make sure that:
   - **Format** is **Portable Executable (PE)**;
   - **Language** is `x86:LE:64:default:windows`.
4. Keep **Destination Folder** and **Name** as they are, or change them.
5. Do not change **Options...**.
6. Click **OK**.
7. The **Import Results Summary** shows. Make sure that:
   - `Executable Format` is `Portable Executable (PE)`;
   - `Language ID` is `x86:LE:64:default`;
   - `Compiler ID` is `windows`;
   - `Minimum Address` is `140000000`.
8. Close the summary.
9. Double-click the program. The CodeBrowser opens.
10. Ghidra asks whether to analyze the program. Click **No**.
11. In the **Program Trees** panel (top left), make sure that the program has these parts:
    `Headers`, `.text`, `.rdata`, `.data`, `.pdata`, `minATL`, `_RDATA`, `.xps0`, `.xps1`,
    `.xps2`, `.rsrc`.
12. Click `.text` in **Program Trees**. Make sure that the Listing shows byte values at
    `140001000`, starting with `48 89 5c 24 08 55`. If it shows `??` there, the section is
    empty: check Step 7.

## Step 10: Load the PDB

1. Close all other programs that are open in Ghidra, to free memory. Close other large programs
   on the computer too, such as browsers and the game.
2. In the CodeBrowser, select **File > Load PDB File...**.

   Do not use **File > Import File** for the PDB. That treats the PDB as a raw program and asks
   for a language. If you see that dialog, click **Cancel**.
3. Select `GT_x64_Release.pdb` from the game install folder. The **Load PDB for
   Growtopia-5.43-dumped.exe** dialog opens.
4. The dialog shows these values. They are expected:
   - **PDB Name**: `Missing` (red);
   - **PDB Unique ID**: `Missing` (red);
   - **PDB Age**: `0`;
   - a red mark next to **PDB Location**;
   - a red mark on **Config...**;
   - the text `WARNING: Selected PDB is not an exact match!`.

   The protector removed the EXE's link to its PDB, so Ghidra has nothing to compare against.
   [Why the EXE and the PDB match](#why-the-exe-and-the-pdb-match) shows that they belong
   together.
5. Keep **Parser** on **Universal**. Keep **Control** on **Process All**. Do not change
   **Config...** or **Advanced**.
6. Click **Load**.
7. The **Mismatched Pdb File Warning** window says "Invalid disassembly may be produced!".
   Click **Yes**.
8. Wait. The status bar at the bottom right shows an hourglass, a percentage that stays near
   `0%`, and a counter such as `Disassembled 883 K` that keeps going up. This takes about
   15–45 minutes. It can look stuck for several minutes.

   While the hourglass shows: do not close Ghidra, do not save, and do not start other work in
   Ghidra.
9. The Console fills with warnings. These are expected:
   - About two dozen `PDB Warning: … Symbol name exceeds maximum length of 2000`. These are very
     long Boost and C++ standard-library template names (`boost::signals2`, `std::_Tree`,
     `std::unordered_map`). Ghidra skips only those names. The functions stay, without a name.
     Game names such as `Tile`, `Entity`, `VariantList`, `eItemID`, `AccountType` appear inside
     these messages and load normally.
   - A few `Warning: Did not create data type … Preferring existing datatype`. These are
     duplicate types (for example `int` and `long`).
   - A few `Failed to apply function at address … attempting to use possible existing
     function`. Ghidra keeps the existing function at those addresses.

   An **out of memory** error is a real problem. Then close other programs, increase
   `MAXMEM_DEFAULT` in Step 3, restart Ghidra, and do Step 10 again.
10. When the hourglass is gone, select **File > Save**.

## Step 11: Analyze and check

1. Select **Analysis > Auto Analyze**.
2. Keep the default analyzers. Click **Analyze**. Wait until the hourglass is gone. This can
   take a long time.
3. In the **Symbol Tree** panel (left), type `MainMenuCreate` in its **Filter** box.
4. Double-click the result.
5. Make sure that:
   - the **Listing** shows instructions (`MOV`, `CALL`, …), not `??`;
   - the **Decompiler** (right) shows C-like code with named functions and types.

   If the Listing shows `??` at the function start, click the first line and press **D**
   (disassemble).
6. Select **File > Save**.

## Why the EXE and the PDB match

Ghidra cannot check this itself, because the protector removed the EXE's debug directory. These
checks were made on the files:

- **Link times.** The PDB's signature is its link time: 2026-03-09 07:18:59 UTC
  (`0x69ae7463`). The EXE's link time is 2026-03-09 07:19:02 UTC (`0x69ae7466`), 3 seconds
  later. That is one build.
- **Section layout.** The PDB stores the program's original section table. Six sections match
  the EXE exactly:

  | Section | Address (RVA) | Size |
  | --- | --- | --- |
  | `.text` | `0x1000` | `0x1dceab8` |
  | `.rdata` | `0x1dd0000` | `0x62da88` |
  | `.data` | `0x23fe000` | `0x32aa3c` |
  | `.pdata` | `0x2729000` | `0x137628` |
  | `minATL` | `0x2861000` | `0x18` |
  | `_RDATA` | `0x2862000` | `0x30` |

  The protector replaced the original `.rsrc` and `.reloc` with `.xps0`, `.xps1`, `.xps2` and a
  new `.rsrc`.
- **Base address.** The game ran at `0x140000000`, the base the PDB expects, so every PDB
  address lands on the right byte.
- **Source.** Both files come out of the same Ubisoft-signed installer (Step 1 and Step 4).
- **Same files as archive.org.** The separate downloads `Growtopia (x64).exe` and
  `GT_x64_Release.pdb` on archive.org have the same MD5 hashes as the installed files.

PDB facts: MSF 7.00, 4096-byte blocks, 2,210 streams, PDB age 1, GUID
`c9dabbcb-916e-4ead-b69a-5455948484ea`, about 759,000 type records.

## Known limits

- The protector rewrote some code into `.xps0`. Those parts can decompile poorly.
- Decompiled code is Ghidra's reconstruction. Original comments are not recovered, and inlined
  functions are merged into their callers.
- About two dozen long library template names are missing (Step 10).
- The dump is one moment of a running game. `.data` holds the values from that moment, not the
  values on disk.
- This is version 5.43. Check findings against newer versions before you rely on them.

## Script 1: inspect_runtime_dump.py

Save as `%USERPROFILE%\GT543\inspect_runtime_dump.py` (Step 2). It reads a full-memory dump,
finds the `Growtopia.exe` module, copies its memory into one file in memory layout, and prints a
report. It does not run or change the game.

```python
# SPDX-License-Identifier: MIT
"""Validate a full minidump and inspect only its recorded Growtopia image.

Outputs are mapped analysis bytes, not a reconstructed runnable PE. Missing
memory is explicitly recorded and zero-filled in the optional mapped image.
Other modules and unrelated heap contents are not extracted or string-scanned.
"""
import argparse
from datetime import datetime, timezone
import hashlib
import json
import mmap
from pathlib import Path
import re
import struct


def inspect(path, output):
    with path.open('rb') as source, mmap.mmap(source.fileno(), 0, access=mmap.ACCESS_READ) as data:
        def check(offset, size):
            if offset < 0 or size < 0 or offset+size > len(data):
                raise ValueError('Truncated minidump range')
        def unpack(fmt, offset):
            check(offset, struct.calcsize(fmt))
            return struct.unpack_from(fmt, data, offset)
        sig, version, count, directory, checksum, timestamp, flags = unpack('<4sIIIIIQ',0)
        if sig != b'MDMP' or not flags & 2:
            raise ValueError('Expected full-memory minidump')
        check(directory,count*12)
        streams = {}
        for i in range(count):
            kind,size,rva = unpack('<III',directory+i*12)
            check(rva,size)
            if kind:
                if kind in streams:
                    raise ValueError('Duplicate stream type')
                streams[kind] = dict(size=size,rva=rva)
        def stream(kind):
            return streams[kind]['rva']
        def text(rva):
            length, = unpack('<I',rva)
            check(rva+4,length)
            return data[rva+4:rva+4+length].decode('utf-16le')
        module_count, = unpack('<I',stream(4))
        if 4+module_count*108 > streams[4]['size']:
            raise ValueError('Truncated module list')
        modules = []
        for i in range(module_count):
            base,size,check_sum,stamp,name = unpack('<QIIII',stream(4)+4+i*108)
            modules.append(dict(path=text(name),base=base,size=size,timestamp=stamp))
        selected = [m for m in modules if m['path'].replace('\\','/').rsplit('/',1)[-1].lower() == 'growtopia.exe']
        if len(selected) != 1:
            raise ValueError('Expected one recorded Growtopia.exe module')
        module = selected[0]
        base,end = module['base'],module['base']+module['size']
        range_count,payload = unpack('<QQ',stream(9))
        if 16+range_count*16 > streams[9]['size']:
            raise ValueError('Truncated memory descriptor list')
        ranges = []
        for i in range(range_count):
            address,size = unpack('<QQ',stream(9)+16+i*16)
            check(payload,size)
            ranges.append((address,address+size,payload))
            payload += size
        ranges.sort()
        for prior,current in zip(ranges,ranges[1:]):
            if prior[1] > current[0]:
                raise ValueError('Overlapping memory descriptors')
        image = bytearray(module['size'])
        covered = []
        for start,stop,offset in ranges:
            a,b = max(base,start),min(end,stop)
            if a < b:
                image[a-base:b-base] = data[offset+a-start:offset+b-start]
                covered.append((a-base,b-base))
        missing = []
        cursor = 0
        for a,b in covered:
            if a > cursor:
                missing.append(dict(rva=hex(cursor),size=a-cursor))
            cursor = b
        if cursor < module['size']:
            missing.append(dict(rva=hex(cursor),size=module['size']-cursor))
        if image[:2] != b'MZ':
            raise ValueError('Recorded module does not have PE headers')
        pe, = struct.unpack_from('<I',image,0x3c)
        if image[pe:pe+4] != b'PE\0\0':
            raise ValueError('Invalid recorded PE signature')
        machine,nsections = struct.unpack_from('<HH',image,pe+4)
        optional_size, = struct.unpack_from('<H',image,pe+20)
        optional = pe+24
        magic, = struct.unpack_from('<H',image,optional)
        if machine != 0x8664 or magic != 0x20b:
            raise ValueError('Expected AMD64 PE32+')
        preferred_base, = struct.unpack_from('<Q',image,optional+24)
        image_size, = struct.unpack_from('<I',image,optional+56)
        if image_size != module['size']:
            raise ValueError('Module and PE image sizes disagree')
        sections = []
        for i in range(nsections):
            off = optional+optional_size+i*40
            name = image[off:off+8].rstrip(b'\0').decode('ascii','replace')
            size,rva,raw_size,raw_offset = struct.unpack_from('<IIII',image,off+8)
            if rva+size > len(image):
                raise ValueError('Section outside mapped module')
            body = image[rva:rva+size]
            gaps = [gap for gap in missing if int(gap['rva'],16) < rva+size and int(gap['rva'],16)+gap['size'] > rva]
            sections.append(dict(name=name,rva=hex(rva),runtime_va=hex(base+rva),virtual_size=size,
                                 raw_size_in_recorded_header=raw_size,missing_ranges=gaps,
                                 nonzero_bytes=sum(byte != 0 for byte in body),
                                 sha256=hashlib.sha256(body).hexdigest(),prefix_hex=body[:32].hex()))
        needles = ['server_data.php','OnSendToServer','OnSuperMainStartAcceptLogon',
                   'tankIDName|','game_version|','enet','ENet','sendto','recvfrom',
                   'WSASendTo','WSARecvFrom','getaddrinfo','WSAStartup','5.62','5.63','accountAge','logon-name']
        matches = []
        for needle in needles:
            for encoding,raw in [('ascii',needle.encode()),('utf16le',needle.encode('utf-16le'))]:
                found = [m.start() for m in re.finditer(re.escape(raw),image)]
                if found:
                    matches.append(dict(needle=needle,encoding=encoding,count=len(found),
                                        rvas=[hex(rva) for rva in found[:20]],
                                        runtime_vas=[hex(base+rva) for rva in found[:20]]))
        pid = None
        if 15 in streams:
            misc_size,misc_flags,process_id = unpack('<III',stream(15))
            if misc_flags & 1:
                pid = process_id
        report = dict(dump_path=str(path.resolve()),dump_size=len(data),
                      dump_sha256=hashlib.sha256(data).hexdigest(),
                      dump_timestamp_utc=datetime.fromtimestamp(timestamp,timezone.utc).isoformat(),
                      flags=hex(flags),stream_count=count,memory_range_count=range_count,
                      memory_payload_end=payload,process_id=pid,module_count=module_count,
                      module_path=module['path'],runtime_base=hex(base),preferred_base=hex(preferred_base),
                      module_size=module['size'],mapped_image_sha256=hashlib.sha256(image).hexdigest(),
                      missing_module_ranges=missing,sections=sections,literal_matches=matches,
                      limitations=['Historical process snapshot, not current live memory.',
                                   'Only the main module is inspected; heap strings, other modules, imports and VM semantics remain outside this pass.',
                                   'Mapped image has virtual section layout and zero-filled recorded gaps; not a runnable unpacked PE.'])
        output.mkdir(parents=True,exist_ok=True)
        image_path = output/'growtopia-mapped-image.bin'
        if image_path.exists():
            raise FileExistsError('Mapped output already exists; select a fresh directory')
        image_path.write_bytes(image)
        report['mapped_image_path'] = str(image_path.resolve())
        (output/'runtime-image-report.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf-8')
        return {key:report[key] for key in ('process_id','runtime_base','module_size','missing_module_ranges','sections','literal_matches','mapped_image_path')}


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('dump',type=Path)
    parser.add_argument('--output',type=Path,required=True)
    args = parser.parse_args()
    print(json.dumps(inspect(args.dump,args.output),indent=2))
```

## Script 2: make_loadable_pe.py

Save as `%USERPROFILE%\GT543\make_loadable_pe.py` (Step 2). It reads the image from Step 6 and
writes a copy whose PE section table points every section at its own data, so Ghidra can import
it as a PE file. The input file is not changed.

```python
# SPDX-License-Identifier: MIT
"""Make a mapped memory image of a PE module loadable as a PE file.

A memory dump stores each section at its memory address (RVA). The PE header in the
dump still describes the packed file on disk, where some sections have no file data.
This script writes a copy whose section table points every section at its own RVA:

    PointerToRawData = VirtualAddress
    SizeOfRawData    = VirtualSize (limited to the end of the image)
    FileAlignment    = SectionAlignment

It also clears the Security (certificate) directory, because that directory uses a file
offset that is not valid in a memory image. All other bytes are copied unchanged.
The input file is not modified.
"""
import argparse
import hashlib
from pathlib import Path
import struct


def make_loadable(source, target):
    image = bytearray(source.read_bytes())
    if image[:2] != b'MZ':
        raise ValueError('Input does not start with an MZ header')
    pe, = struct.unpack_from('<I', image, 0x3c)
    if image[pe:pe + 4] != b'PE\0\0':
        raise ValueError('Invalid PE signature')
    machine, nsections = struct.unpack_from('<HH', image, pe + 4)
    optional_size, = struct.unpack_from('<H', image, pe + 20)
    optional = pe + 24
    magic, = struct.unpack_from('<H', image, optional)
    if machine != 0x8664 or magic != 0x20b:
        raise ValueError('Expected an AMD64 PE32+ image')
    image_base, = struct.unpack_from('<Q', image, optional + 24)
    section_alignment, file_alignment = struct.unpack_from('<II', image, optional + 32)
    image_size, = struct.unpack_from('<I', image, optional + 56)
    if image_size != len(image):
        raise ValueError('SizeOfImage %#x does not match the file size %#x' % (image_size, len(image)))

    struct.pack_into('<I', image, optional + 36, section_alignment)
    security_entry = optional + 112 + 4 * 8
    old_security = struct.unpack_from('<II', image, security_entry)
    struct.pack_into('<II', image, security_entry, 0, 0)

    rows = []
    table = optional + optional_size
    for i in range(nsections):
        entry = table + i * 40
        name = image[entry:entry + 8].rstrip(b'\0').decode('ascii', 'replace')
        virtual_size, rva, raw_size, raw_offset = struct.unpack_from('<IIII', image, entry + 8)
        if rva >= len(image):
            raise ValueError('Section %s starts outside the image' % name)
        new_size = min(virtual_size, len(image) - rva)
        struct.pack_into('<II', image, entry + 16, new_size, rva)
        rows.append((name, rva, virtual_size, raw_size, raw_offset, new_size))

    if target.exists():
        raise FileExistsError('Output already exists; choose a new file name')
    target.write_bytes(image)

    print('Image base:        %#x' % image_base)
    print('Section alignment: %#x (file alignment was %#x)' % (section_alignment, file_alignment))
    print('Security directory cleared (was offset %#x, size %#x)' % old_security)
    print('%-8s %-10s %-10s %-22s %s' % ('Section', 'RVA', 'VSize', 'Old raw (offset/size)', 'New raw (offset/size)'))
    for name, rva, vsize, raw_size, raw_offset, new_size in rows:
        print('%-8s %#-10x %#-10x %#-10x/%#-10x  %#-10x/%#x' % (name, rva, vsize, raw_offset, raw_size, rva, new_size))
    print('Output:            %s' % target)
    print('Output SHA-256:    %s' % hashlib.sha256(image).hexdigest())


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('image', type=Path, help='growtopia-mapped-image.bin from inspect_runtime_dump.py')
    parser.add_argument('output', type=Path, help='new file to write, for example Growtopia-5.43-dumped.exe')
    args = parser.parse_args()
    make_loadable(args.image, args.output)
```
