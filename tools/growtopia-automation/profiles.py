"""Private working data for each fresh reference process."""

import json
import os
import shutil
import uuid
from pathlib import Path

import frida


def launch_private(exe):
    root = (
        Path(os.environ["LOCALAPPDATA"])
        / "GrowtopiaRewrite"
        / "instances"
        / uuid.uuid4().hex
    )
    if not str(root).isascii() or len(str(root)) > 180:
        raise RuntimeError("Profile requires a short ANSI-compatible path")
    (root / "Growtopia").mkdir(parents=True)
    work = root / "work"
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
