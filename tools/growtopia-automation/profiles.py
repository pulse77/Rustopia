"""Private working data for each fresh reference process."""

import json
import os
import shutil
import uuid
from pathlib import Path

import frida


def instance_dir():
    return Path(os.environ["LOCALAPPDATA"]) / "GrowtopiaRewrite" / "instances"


def profile_dir(profile_id):
    if uuid.UUID(hex=profile_id).hex != profile_id:
        raise ValueError("Use a profile ID from gt_list_profiles")
    root = instance_dir() / profile_id
    if root.resolve() != root or not (root / "Growtopia" / "save.dat").is_file():
        raise ValueError("Missing saved private profile")
    for name in ("Growtopia", "work"):
        folder = root / name
        if folder.resolve() != folder or not folder.is_dir():
            raise ValueError("Invalid profile folder")
    return root


def launch_private(exe, profile_id=None):
    root = profile_dir(profile_id) if profile_id else instance_dir() / uuid.uuid4().hex
    if not str(root).isascii() or len(str(root)) > 180:
        raise RuntimeError("Profile requires a short ANSI-compatible path")
    work = root / "work"
    if not profile_id:
        (root / "Growtopia").mkdir(parents=True)
        work.mkdir()
        for folder in ("audio", "interface", "game"):
            shutil.copytree(exe.parent / folder, work / folder)
        for file in exe.parent.glob("*.dat"):
            shutil.copy2(file, work / file.name)

    # Start only the pinned game, before its first save-path lookup.
    pid = frida.spawn([str(exe)], cwd=str(work))
    try:
        target = frida.attach(pid)
        try:
            code = Path(__file__).with_name("profile.js").read_text(encoding="utf8")
            script = target.create_script(
                "const profile = " + json.dumps(str(root)) + ";\n" + code
            )
            script.load()
            if not script.exports_sync.install():
                raise RuntimeError("Profile not installed")
            # This process-local redirect must survive an MCP restart until game exit.
            script.eternalize()
        finally:
            target.detach()
        frida.resume(pid)
    except BaseException:
        frida.kill(pid)
        raise
    return pid, root
