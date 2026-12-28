# SPDX-License-Identifier: MIT
"""Verify the 5.63 integrity-patch profile against the analyzed runtime dump."""
import argparse
import hashlib
import json
import os
from pathlib import Path

EXPECTED_NAMES = {
    "error_49_mutex_bypass",
    "code_modified_guard_bypass",
    "cheat_engine_tool_scan_bypass",
    "veh_debugger_tool_scan_bypass",
    "process_scanner_bypass",
}
EXPECTED_EXE_SHA256 = "a1cfae9542e76f3da536eaddd664a693f937c673b6129c74fd46bd75032d66b2"
EXPECTED_SNAPSHOT_SHA256 = "54b5b6272c731fa28fb85d3f4d64256ee5e68d7817a74d2b4843bf1407571b9a"
EXPECTED_IMAGE_SIZE = 59916288
EXPECTED_ANTI_DEBUG = {
    "peb_being_debugged_cleared",
    "peb_nt_global_flag_cleared",
    "is_debugger_present_hook",
    "check_remote_debugger_present_hook",
    "nt_query_information_process_hook",
    "nt_set_information_thread_hook",
    "nt_query_system_information_hook",
    "dbg_ui_remote_breakin_restored",
}
EXPECTED_ANTI_DEBUG_HOOKS = {
    ("kernel32.dll", "IsDebuggerPresent"),
    ("kernel32.dll", "CheckRemoteDebuggerPresent"),
    ("kernelbase.dll", "IsDebuggerPresent"),
    ("kernelbase.dll", "CheckRemoteDebuggerPresent"),
    ("ntdll.dll", "NtQueryInformationProcess"),
    ("ntdll.dll", "NtSetInformationThread"),
    ("ntdll.dll", "NtQuerySystemInformation"),
}
EXPECTED_ANTI_DEBUG_RESTORES = {
    ("ntdll.dll", "DbgUiRemoteBreakin"),
}


def verify(profile_path, snapshot_path, logger_path):
    profile = json.loads(profile_path.read_text(encoding="utf-8-sig"))
    assert profile.get("format") == 2, "Unexpected capture-profile format"
    assert profile["executable_sha256"] == EXPECTED_EXE_SHA256, "Executable identity changed"
    assert profile.get("suppress_app_integrity_fail") is True, "Integrity-report suppression disabled"
    patches = profile["patches"]
    assert len(patches) == len(EXPECTED_NAMES), "Duplicate patch descriptors"
    assert {patch["name"] for patch in patches} == EXPECTED_NAMES, "Patch names changed"
    snapshot = snapshot_path.read_bytes()
    snapshot_sha256 = hashlib.sha256(snapshot).hexdigest()
    assert snapshot_sha256 == EXPECTED_SNAPSHOT_SHA256, "Snapshot identity changed"
    assert len(snapshot) == EXPECTED_IMAGE_SIZE, "Snapshot image size changed"
    assert snapshot[:2] == b"MZ", "Snapshot is not a PE image"
    pe = int.from_bytes(snapshot[0x3C:0x40], "little")
    assert snapshot[pe:pe + 4] == b"PE\0\0", "Snapshot PE signature mismatch"
    optional = pe + 24
    assert int.from_bytes(snapshot[optional:optional + 2], "little") == 0x20B, "Not PE32+"
    image_base = int.from_bytes(snapshot[optional + 24:optional + 32], "little")
    assert image_base == 0x140000000, "Unexpected image base"
    assert int.from_bytes(snapshot[optional + 56:optional + 60], "little") == EXPECTED_IMAGE_SIZE, "PE image size changed"
    logger = logger_path.read_text(encoding="utf-8")
    anti_debug = profile.get("anti_debug", [])
    assert set(anti_debug) == EXPECTED_ANTI_DEBUG, "Anti-debug bypass list changed"
    for name in anti_debug:
        assert name in logger, f"logger.cpp lacks anti-debug pass string {name}"
    anti_debug_hooks = profile.get("anti_debug_hooks", [])
    hook_pairs = {(entry["module"].lower(), entry["export"]) for entry in anti_debug_hooks}
    assert hook_pairs == EXPECTED_ANTI_DEBUG_HOOKS, "Anti-debug hook list changed"
    for module, export in sorted(hook_pairs):
        assert export in logger, f"logger.cpp lacks anti-debug export {export}"
    anti_debug_restores = profile.get("anti_debug_restores", [])
    restore_pairs = {(entry["module"].lower(), entry["export"]) for entry in anti_debug_restores}
    assert restore_pairs == EXPECTED_ANTI_DEBUG_RESTORES, "Anti-debug restore list changed"
    for module, export in sorted(restore_pairs):
        assert export in logger, f"logger.cpp lacks anti-debug restore export {export}"
    checked = []
    checked_hooks = []
    destroy = profile["packet_destroy"]
    destroy_rva = int(destroy["rva"], 16)
    destroy_prefix = bytes.fromhex(destroy["prefix_hex"])
    assert destroy_prefix == snapshot[destroy_rva:destroy_rva + len(destroy_prefix)], "Packet-destroy fingerprint mismatch"
    assert destroy["prefix_hex"] in logger, "logger.cpp lacks packet-destroy fingerprint"
    for hook in profile["hooks"]:
        rva = int(hook["rva"], 16)
        prefix = bytes.fromhex(hook["prefix_hex"])
        assert prefix == snapshot[rva:rva + len(prefix)], f"{hook['name']}: hook fingerprint mismatch"
        assert hook["prefix_hex"] in logger, f"logger.cpp lacks {hook['name']} fingerprint"
        checked_hooks.append({"name": hook["name"], "rva": hook["rva"], "prefix_hex": hook["prefix_hex"]})
    for patch in patches:
        rva = int(patch["rva"], 16)
        context = bytes.fromhex(patch["context_hex"])
        original = bytes.fromhex(patch["original_hex"])
        patched = bytes.fromhex(patch["patched_hex"])
        offset = int(patch["write_offset"])
        assert original and len(original) == len(patched), f"{patch['name']}: bad lengths"
        assert 0 <= offset <= len(context) - len(original), f"{patch['name']}: bad offset"
        assert context[offset:offset + len(original)] == original, f"{patch['name']}: original mismatch"
        actual = snapshot[rva:rva + len(context)]
        assert actual == context, f"{patch['name']}: snapshot context mismatch"
        patched_context = context[:offset] + patched + context[offset + len(patched):]
        assert patched_context != context, f"{patch['name']}: patch is a no-op"
        for field in ("name", "context_hex", "original_hex", "patched_hex"):
            assert patch[field] in logger, f"{patch['name']}: logger.cpp lacks {field}"
        checked.append({
            "name": patch["name"],
            "va": hex(image_base + rva + offset),
            "context_rva": patch["rva"],
            "original_hex": patch["original_hex"],
            "patched_hex": patch["patched_hex"],
            "patched_context_hex": patched_context.hex(),
        })
    return {
        "profile_format": profile["format"],
        "executable_sha256": profile["executable_sha256"],
        "dll_sha256": profile["dll_sha256"],
        "snapshot_path": str(snapshot_path),
        "snapshot_sha256": snapshot_sha256,
        "snapshot_bytes": len(snapshot),
        "packet_destroy": {"rva": destroy["rva"], "prefix_hex": destroy["prefix_hex"]},
        "hooks": checked_hooks,
        "patches": checked,
        "anti_debug": sorted(anti_debug),
        "anti_debug_hooks": [
            {"module": module, "export": export} for module, export in sorted(hook_pairs)
        ],
        "anti_debug_restores": [
            {"module": module, "export": export} for module, export in sorted(restore_pairs)
        ],
    }


def main():
    here = Path(__file__).resolve().parent
    default_snapshot = (
        Path(os.environ["LOCALAPPDATA"]) / "GrowtopiaRewrite" / "analysis" / "5.63-runtime" /
        "snapshot-20261217T153153340Z" /
        "Growtopia-5.63-runtime-20261217T153153340Z.analysis.bin"
    )
    parser = argparse.ArgumentParser()
    parser.add_argument("--profile", type=Path, default=here / "build-filter" / "capture-profile.json")
    parser.add_argument("--snapshot", type=Path, default=default_snapshot)
    parser.add_argument("--logger", type=Path, default=here / "logger.cpp")
    args = parser.parse_args()
    print(json.dumps(verify(args.profile, args.snapshot, args.logger), indent=2))


if __name__ == "__main__":
    main()
