"""Read-only Windows 2.994 dialog probe with fresh process/module verification.

Entity/VariantDB layouts: 14001dc6c, 14001e44c, 140020554, 140020590,
14006a6c8, 14006ce20, 14002f180, 14002f318. No remote writes or execution.
Text is read only from descendants of a named fixture dialog, never login UI.
"""
import argparse
import ctypes as c
from ctypes import wintypes as w
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import struct


class Module(c.Structure):
    _fields_ = [(name, typ) for name, typ in (
        ("size", w.DWORD), ("module_id", w.DWORD), ("pid", w.DWORD),
        ("global_usage", w.DWORD), ("process_usage", w.DWORD),
        ("base", c.POINTER(c.c_ubyte)), ("base_size", w.DWORD),
        ("handle", w.HMODULE), ("module_name", w.WCHAR * 256),
        ("path", w.WCHAR * 260))]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("pid", type=int)
    parser.add_argument("--dialog", choices=("probe_drop", "probe_trash", "probe_trash_confirm", "probe_info", "probe_buttons", "door_edit"))
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    k = c.WinDLL("kernel32", use_last_error=True)
    k.OpenProcess.argtypes = [w.DWORD, w.BOOL, w.DWORD]; k.OpenProcess.restype = w.HANDLE
    k.CloseHandle.argtypes = [w.HANDLE]
    k.QueryFullProcessImageNameW.argtypes = [w.HANDLE, w.DWORD, w.LPWSTR, c.POINTER(w.DWORD)]
    k.CreateToolhelp32Snapshot.argtypes = [w.DWORD, w.DWORD]; k.CreateToolhelp32Snapshot.restype = w.HANDLE
    k.Module32FirstW.argtypes = [w.HANDLE, c.POINTER(Module)]
    k.Module32NextW.argtypes = [w.HANDLE, c.POINTER(Module)]
    k.ReadProcessMemory.argtypes = [w.HANDLE, c.c_void_p, c.c_void_p, c.c_size_t, c.POINTER(c.c_size_t)]
    h = k.OpenProcess(0x1010, False, args.pid)
    if not h: raise c.WinError(c.get_last_error())
    try:
        path = c.create_unicode_buffer(32768); length = w.DWORD(len(path))
        if not k.QueryFullProcessImageNameW(h, 0, path, c.byref(length)): raise c.WinError(c.get_last_error())
        expected = Path(__file__).resolve().parents[2] / "gameFiles/patched/Growtopia-v2.994-debuggable/Growtopia.debuggable.exe"
        if Path(path.value).resolve() != expected.resolve(): raise RuntimeError("PID is not the approved patched client")
        snapshot = k.CreateToolhelp32Snapshot(0x18, args.pid)
        if snapshot == c.c_void_p(-1).value: raise c.WinError(c.get_last_error())
        try:
            entry = Module(); entry.size = c.sizeof(entry)
            found = k.Module32FirstW(snapshot, c.byref(entry))
            base = None
            while found:
                if Path(entry.path).resolve() == expected.resolve():
                    base = c.cast(entry.base, c.c_void_p).value; module_size = entry.base_size; break
                found = k.Module32NextW(snapshot, c.byref(entry))
            if base is None: raise RuntimeError("verified executable module not found")
        finally: k.CloseHandle(snapshot)

        def read(address, size):
            if not address or size > 65536: raise RuntimeError("invalid bounded read")
            data = (c.c_ubyte * size)(); count = c.c_size_t()
            if not k.ReadProcessMemory(h, address, data, size, c.byref(count)) or count.value != size:
                raise c.WinError(c.get_last_error())
            return bytes(data)

        def u64(address): return struct.unpack("<Q", read(address, 8))[0]
        def u32(address): return struct.unpack("<I", read(address, 4))[0]
        def text(address, bound=1024):
            header = read(address, 32)
            size, capacity = struct.unpack_from("<QQ", header, 16)
            if size > bound or size > capacity: raise RuntimeError("invalid bounded std::string")
            raw = header[:size] if capacity < 16 else read(struct.unpack_from("<Q", header)[0], size) if size else b""
            return raw.decode("utf-8", "replace")

        def listing(entity, offset):
            head = u64(entity + offset); node = u64(head); seen = set()
            while node != head:
                if node in seen or len(seen) >= 1024: raise RuntimeError("invalid bounded entity list")
                seen.add(node); yield u64(node + 16); node = u64(node)

        def properties(db, wanted):
            head = u64(db + 16); node = u64(head); result = {}; seen = set()
            while node != head:
                if node in seen or len(seen) >= 1024: raise RuntimeError("invalid bounded VariantDB list")
                seen.add(node); key = text(node + 16, 256)
                if key in wanted:
                    variant = u64(node + 48); tag = u32(variant)
                    value = None
                    if tag == 3: value = list(struct.unpack("<ff", read(variant + 16, 8)))
                    elif tag in (5, 9): value = u32(variant + 16)
                    elif tag == 1: value = struct.unpack("<f", read(variant + 16, 4))[0]
                    elif tag == 2: value = text(variant + 32)
                    result[key] = {"address": hex(variant), "tag": tag, "value": value}
                node = u64(node)
            return result

        app = u64(base + 0x40a730); game = u64(app + 0xb10); root = app + 0x908
        result = {"utc": datetime.now(timezone.utc).isoformat(), "pid": args.pid,
                  "executable": path.value, "module_base": hex(base), "module_size": module_size,
                  "sha256": hashlib.sha256(expected.read_bytes()).hexdigest(),
                  "ghidra_image_base": "0x140000000", "app_global_rva": "0x40a730",
                  "app_global_runtime": hex(base + 0x40a730), "app": hex(app), "game": hex(game),
                  "selected_item": u32(game + 0x1f0), "root": hex(root), "entities": []}
        seen = set()
        def fixture_name(entity, depth=0):
            if depth > 8: return None
            props = properties(entity + 0x88, {"returnName"})
            name = props.get("returnName", {}).get("value")
            if name: return name
            for child in listing(entity, 0x68):
                name = fixture_name(child, depth + 1)
                if name: return name
            return None

        def visit(entity, parent, depth, dialog=False):
            if entity in seen or len(seen) >= 2048 or depth > 20: raise RuntimeError("invalid bounded GUI tree")
            seen.add(entity); name = text(entity + 0x48, 256)
            candidate = dialog or (name == "GenericDialog" and bool(args.dialog))
            wanted = {"pos2d", "size2d", "scale2d"}
            if candidate: wanted.add("returnName")
            props = properties(entity + 0x88, wanted)
            if name == "GenericDialog" and args.dialog:
                candidate = fixture_name(entity) == args.dialog
            if candidate:
                props.update(properties(entity + 0x88, {"embed_data", "checked", "disabled"}))
            if depth <= 2 or candidate:
                row = {"address": hex(entity), "parent": hex(parent) if parent else None,
                       "name": name, "depth": depth, "properties": props, "components": []}
                if candidate:
                    for component in listing(entity, 0x78):
                        component_name = text(component + 0x20, 256)
                        component_wanted = {"text", "inputLengthMax", "inputType", "filtering", "font", "fontID", "fontScale", "scale", "alignment", "color", "borderColor", "bmpBorderFileName"}
                        if "password" in name.lower(): component_wanted.discard("text")
                        row["components"].append({"address": hex(component), "name": component_name,
                            "properties": properties(component + 0x48, component_wanted)})
                result["entities"].append(row)
            for child in listing(entity, 0x68): visit(child, entity, depth+1, candidate)
        visit(root, None, 0)
        output = json.dumps(result, indent=2, allow_nan=False) + "\n"
        if args.output:
            args.output.parent.mkdir(parents=True, exist_ok=True); args.output.write_text(output, encoding="utf-8")
        else: print(output, end="")
    finally: k.CloseHandle(h)


if __name__ == "__main__": main()
