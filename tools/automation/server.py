"""Session-owned Windows 2.994 native automation over stdio."""

import json
import re
import time
from pathlib import Path
from typing import Literal

from mcp.server.fastmcp import FastMCP, Image

from client import Session, records, references
from fixture import channel, check_guest_endpoint, fixture, receipt, tile_receipt
from native import invoke
from profiles import instance_dir, profile_dir

mcp = FastMCP("Growtopia 2.994")
session = Session()
clients = {}


@mcp.tool()
def gt_list_instances() -> dict:
    """List local game PIDs without selecting, attaching or sending input."""
    known = records()
    live = references()
    return {
        "selected": session.child.pid if session.running() else None,
        "instances": [
            {
                "pid": pid,
                "managed": pid in clients and clients[pid].running(),
                "automation_record": pid in known,
                "profile": known.get(pid, {}).get("profile"),
            }
            for pid in live
        ],
    }


@mcp.tool()
def gt_select_instance(pid: int) -> dict:
    """Select a managed PID for subsequent calls. A failed selection leaves no target."""
    global session
    session = Session()
    candidate = clients.get(pid)
    if not candidate or not candidate.running():
        raise RuntimeError(
            "Unmanaged instance. Use gt_recover_session for an abandoned automation client."
        )
    status = candidate.status()
    session = candidate
    return status


def perform(action, arg=""):
    if not session.running():
        raise RuntimeError("No owned client")
    fixture()
    return invoke(session, action, arg)["result"]


@mcp.tool()
def gt_ui_tree() -> dict:
    """Read native entity names, parent indices and component names. No input values."""
    return invoke(session, "tree")


def describe(rows):
    names = {r["name"] for r in rows}
    buttons = [r["name"] for r in rows if "Button2D" in r["components"]]
    for entity, screen in [
        ("ConsoleInputBox", "chat"),
        ("PauseMenu", "pause"),
        ("WorldSelectMenu", "world_selector"),
        ("LegalMenu", "legal"),
        ("InitConnection", "connecting"),
        ("OnlineMenu", "account"),
        ("OptionsMenu", "options"),
        ("MainMenu", "title"),
        ("GameMenu", "world_loaded"),
    ]:
        if entity in names:
            return {"screen": screen, "buttons": buttons}
    return {"screen": "unknown", "buttons": buttons}


@mcp.tool()
def gt_screen() -> dict:
    """Classify active native entities and list instantiated buttons, including hidden ones."""
    if not session.running():
        return {"screen": "not_owned"}
    return describe(gt_ui_tree()["result"])


def wait_screen(expected, seconds=5):
    deadline = time.monotonic() + seconds
    while True:
        state = gt_screen()
        if expected == "account" and state["screen"] == "legal":
            return {"screen": "legal", "user_action_required": True}
        if state["screen"] == expected:
            return {"screen": expected}
        if time.monotonic() > deadline:
            raise TimeoutError(f"Expected {expected}, saw {state['screen']}")
        time.sleep(0.1)


@mcp.tool()
def gt_title_button(button: Literal["play", "options"]) -> dict:
    """Invoke a title action by entity. Stop at the user-operated account screen."""
    perform(button)
    return wait_screen("account" if button == "play" else "options")


@mcp.tool()
def gt_guest_connect() -> dict:
    """Connect an already configured local guest directly from title. No account form or new profile setup."""
    if not session.running() or not session.profile:
        raise RuntimeError("Select a private client first")
    check_guest_endpoint()
    state = perform("guestState")
    if not state["title"] or not state["saved_guest"] or not state["setup_complete"]:
        return {"screen": gt_screen()["screen"], "user_action_required": True}
    perform("guestConnect")
    return wait_screen("world_selector", 20)


@mcp.tool()
def gt_enter_world(name: str = "TEST") -> dict:
    """Call the native world request and wait for a loaded map on the private TEST fixture."""
    if name.upper() != "TEST":
        raise ValueError("This fixture only hosts TEST")
    perform("join", "TEST")
    info = gt_wait_for_state("world_loaded", 15000)
    wait_screen("world_loaded")
    if invoke(session, "worldName")["result"].upper() != "TEST":
        raise RuntimeError("Unexpected native world name")
    channel(session.child.pid)
    return {
        "world": "TEST",
        "state": info["state"],
        "dimensions": [info["width"], info["height"]],
    }


@mcp.tool()
def gt_open_chat() -> dict:
    """Create the game's native console input entity."""
    perform("openChat")
    return wait_screen("chat")


@mcp.tool()
def gt_pause() -> dict:
    """Fire the MENU button's native OnButtonSelected signal."""
    perform("pause")
    return wait_screen("pause")


@mcp.tool()
def gt_back() -> dict:
    """Close chat or resume from pause using the native cleanup function."""
    screen = gt_screen()["screen"]
    if screen not in ("pause", "chat"):
        raise RuntimeError("Only chat and pause can be dismissed")
    perform("resume" if screen == "pause" else "closeChat")
    return wait_screen("world_loaded")


@mcp.tool()
def gt_exit_world() -> dict:
    """Request native world exit and wait for the server-driven selector."""
    if not session.running():
        raise RuntimeError("No owned client")
    channel(session.child.pid)
    if gt_screen()["screen"] == "pause":
        gt_back()
    perform("exit")
    gt_wait_for_state("no_valid_world")
    return wait_screen("world_selector")


@mcp.tool()
def gt_list_controls() -> dict:
    """Enumerate native buttons, labels, sliders and fields with local geometry. Input contents are omitted."""
    return invoke(session, "controls")


@mcp.tool()
def gt_set_text(control_id: str, value: str) -> dict:
    """Set an editable field from gt_list_controls without submitting. Empty string clears."""
    if not re.fullmatch("[a-f0-9]{24}", control_id) or not re.fullmatch(
        "[A-Za-z0-9 ]{0,32}", value
    ):
        raise ValueError(
            "Expected a current control ID and up to 32 plain letters, spaces or digits"
        )
    return perform("setText", {"id": control_id, "value": value})


@mcp.tool()
def gt_set_slider(control_id: str, value: float) -> dict:
    """Set a native Options slider by live ID and normalized progress."""
    if not 0 <= value <= 1:
        raise ValueError("Expected progress from 0 to 1")
    return change_option("slider", control_id, value, "progress")


@mcp.tool()
def gt_set_checkbox(control_id: str, checked: bool) -> dict:
    """Change an Options checkbox only when its current state differs."""
    return change_option("checkbox", control_id, checked, "checked")


def change_option(action, control_id, value, key):
    result = perform(action, {"id": control_id, "value": value})
    time.sleep(0.35)
    control = next(
        (c for c in gt_list_controls()["result"] if c["id"] == control_id), {}
    )
    after = control.get(key)
    return {
        **result,
        "after": after,
        "verified": after is not None and abs(after - value) < 1e-5,
    }


@mcp.tool()
def gt_list_buttons() -> dict:
    """Inspect native Button2D controls by entity path. Presence does not guarantee visibility."""
    return invoke(session, "buttons")


@mcp.tool()
def gt_activate_button(button_id: str) -> dict:
    """Invoke one registered navigation callback by current gt_list_buttons ID. Never use for authentication, consent or destructive actions."""
    if not re.fullmatch("[a-f0-9]{24}", button_id):
        raise ValueError("Expected an ID from gt_list_buttons")
    pressed = perform("button", button_id)
    time.sleep(0.55)
    return {**pressed, "after": gt_screen()}


@mcp.tool()
def gt_press_button(
    name: str,
) -> dict:
    """Resolve a supported Button2D by name and current screen. Quit only leaves TEST from pause."""
    state = gt_screen()
    if name not in state["buttons"]:
        raise RuntimeError("Button not present in native tree")
    actions = {
        ("title", "Online"): lambda: gt_title_button("play"),
        ("title", "Options"): lambda: gt_title_button("options"),
        ("world_selector", "Start"): gt_enter_world,
        ("world_loaded", "CHAT"): gt_open_chat,
        ("world_loaded", "MENU"): gt_pause,
        ("pause", "Back"): gt_back,
        ("pause", "Quit"): gt_exit_world,
    }
    action = actions.get((state["screen"], name))
    if action is None:
        if name == "Quit":
            raise RuntimeError("Quit only leaves TEST from pause")
        buttons = [b for b in gt_list_buttons()["result"] if b["name"] == name]
        if len(buttons) != 1:
            raise RuntimeError(
                "Ambiguous button. Use gt_list_buttons and gt_activate_button."
            )
        return gt_activate_button(buttons[0]["id"])
    return action()


@mcp.tool()
def gt_chat(message: str) -> dict:
    """Submit one plain TEST chat message. Check server receipt. Never retry uncertain delivery."""
    if (
        not re.fullmatch(r"[a-zA-Z0-9][a-zA-Z0-9 .,!?'-]{0,47}", message)
        or message != message.strip()
    ):
        raise ValueError("Expected 1..48 plain ASCII characters, no commands")
    if not session.running():
        raise RuntimeError("No owned client")
    path, connection = channel(session.child.pid)
    if gt_screen()["screen"] == "world_loaded":
        gt_open_chat()
    if channel(session.child.pid) != (path, connection):
        raise RuntimeError("Fixture connection changed")
    with path.open("rb") as f:
        f.seek(0, 2)
        result = perform("chat", message)
        return {"world": "TEST", **result, **receipt(f, connection, message)}


@mcp.tool()
def gt_test_world_chat(profile_id: str | None = None) -> dict:
    """Launch if needed or continue from the current screen. Send hello world once per process via this workflow. Return at manual screens."""
    if not session.running():
        live = records()
        matches = [
            pid
            for pid, entry in live.items()
            if entry.get("profile")
            and profile_id
            and Path(entry["profile"]).name == profile_id
        ]
        if matches:
            gt_recover_session(matches[0])
            return gt_test_world_chat(profile_id)
        if not profile_id and live:
            raise RuntimeError(
                "Select or recover an existing automation PID, or specify a saved profile_id"
            )
        gt_launch(profile_id=profile_id)
        wait_screen("title", 12)
    elif profile_id and Path(session.profile or "").name != profile_id:
        raise RuntimeError("Select the intended instance first")
    pid = session.child.pid
    screen = gt_screen()["screen"]
    if screen == "title":
        guest = gt_guest_connect()
        screen = guest["screen"]
        if screen == "title" and guest.get("user_action_required"):
            screen = gt_title_button("play")["screen"]
    if screen in ("legal", "account"):
        return {"pid": pid, "screen": screen, "user_action_required": True}
    if screen == "world_selector":
        screen = gt_enter_world()["state"]
    if screen != "world_loaded":
        return {"pid": pid, "screen": screen, "status": "navigation_required"}
    if not session.profile:
        raise RuntimeError("An isolated automation profile is required")
    marker = (
        Path(session.profile)
        / f"hello-{pid}-{int(session.child.create_time() * 1000)}.json"
    )
    if marker.exists():
        return {
            "pid": pid,
            "repeated": False,
            "previous": json.loads(marker.read_text()),
        }
    channel(pid)
    with marker.open("x") as f:
        json.dump({"status": "submission_unconfirmed"}, f)
    result = gt_chat("hello world")
    marker.write_text(json.dumps(result))
    return {"pid": pid, **result}


@mcp.tool()
def gt_select_item(item_id: int) -> dict:
    """Select an owned stack through the native game and inventory callbacks."""
    return perform("select", item_id)


def quantity(item_id):
    return next(
        (r["amount"] for r in gt_get_stacks()["stacks"] if r["item"] == item_id), 0
    )


@mcp.tool()
def gt_drop_item(item_id: int, amount: int = 1) -> dict:
    """Drop once at the avatar via the private TEST fixture's /drop. Auto-pickup may be immediate."""
    if item_id in (18, 32) or not 1 <= item_id <= 32767 or not 1 <= amount <= 200:
        raise ValueError("Expected a non-tool stack and quantity 1..200")
    if not session.running():
        raise RuntimeError("No owned client")
    path, connection = channel(session.child.pid)
    before = quantity(item_id)
    if before < amount:
        raise ValueError("Insufficient stack")
    with path.open("rb") as stream:
        stream.seek(0, 2)
        result = perform("drop", {"item": item_id, "amount": amount})
        command = f"action|input\n|text|/drop {item_id} {amount}".encode()
        ack = f"drop: item {item_id} x{amount}.".encode()
        result.update(drop_receipt(stream, connection, command, ack))
    return {**result, "before": before, "after": quantity(item_id)}


def drop_receipt(stream, connection, command, ack, timeout=2):
    deadline = time.monotonic() + timeout
    rx = None
    while time.monotonic() < deadline:
        offset = stream.tell()
        line = stream.readline()
        if not line.endswith(b"\n"):
            stream.seek(offset)
            time.sleep(0.04)
            continue
        row = json.loads(line)
        if row.get("connection_id") != connection:
            continue
        body = bytes.fromhex(row.get("raw_hex", ""))[4:].rstrip(b"\0\n")
        if row.get("direction") == "rx" and body == command:
            rx = row["seq"]
        elif (
            rx
            and row.get("direction") == "tx_queued"
            and row.get("cause_rx") == rx
            and ack in body
        ):
            return {"verified": True, "rx": rx, "tx": row["seq"]}
    return {"verified": False, "rx": rx}


def interact(action, item, x, y):
    if not session.running():
        raise RuntimeError("No owned client")
    path, connection = channel(session.child.pid)
    before = gt_get_tile(x, y)
    with path.open("rb") as stream:
        stream.seek(0, 2)
        result = perform(action, {"item": item, "x": x, "y": y})
        result.update(tile_receipt(stream, connection, x, y, item))
    deadline = time.monotonic() + (0.35 if action == "punch" else 1.5)
    while True:
        time.sleep(0.08)
        after = gt_get_tile(x, y)
        changed = any(before[k] != after[k] for k in ("foreground", "background"))
        if changed or time.monotonic() >= deadline:
            break
    layer = "background" if result["type"] == 18 else "foreground"
    return {
        **result,
        "before": before,
        "after": after,
        "layer_changed": changed,
        "placed": None if action == "punch" else changed and after[layer] == item,
    }


@mcp.tool()
def gt_punch(x: int, y: int) -> dict:
    """Send one native fist interaction at a reachable TEST tile. Damage may leave layers unchanged."""
    return interact("punch", 18, x, y)


@mcp.tool()
def gt_place(item_id: int, x: int, y: int) -> dict:
    """Select and place one ordinary block on a nearby free TEST layer."""
    return interact("place", item_id, x, y)


@mcp.tool()
def gt_plant(seed_id: int, x: int, y: int) -> dict:
    """Plant a seed in a nearby vacant TEST tile above ground. No splicing."""
    return interact("plant", seed_id, x, y)


@mcp.tool()
def gt_walk_to(x: int, auto_jump: bool = True, timeout_ms: int = 1400) -> dict:
    """Move horizontally toward an avatar pixel X. Jump on obstruction. Report settled error."""
    if not 100 <= timeout_ms <= 1700:
        raise ValueError("Expected timeout 100..1700ms")
    if not 0 <= x < gt_get_player().get("width", 0) * 32:
        raise ValueError("Outside current world")
    result = perform("walk", {"x": x, "ms": timeout_ms, "jump": auto_jump})
    time.sleep(0.32)
    end = gt_get_player()
    if end["state"] != "world_loaded":
        raise RuntimeError("World changed")
    return {
        **result,
        "target": x,
        "settled_x": end["x"],
        "reached": abs(x - end["x"]) <= 5,
    }


@mcp.tool()
def gt_move(direction: Literal["left", "right"], duration_ms: int = 200) -> dict:
    """Hold the controller direction for 20..1500 game milliseconds. Returns measured X."""
    if not 20 <= duration_ms <= 1500:
        raise ValueError("Expected 20..1500 game milliseconds")
    return perform(direction, duration_ms)


@mcp.tool()
def gt_jump() -> dict:
    """Request an avatar jump and report Y and grounded state after the hold."""
    return perform("jump")


@mcp.tool()
def gt_zoom(steps: int) -> dict:
    """Apply 1..8 signed native proportional camera steps. Returns actual scale."""
    if not 1 <= abs(steps) <= 8:
        raise ValueError("Expected 1..8 signed steps")
    return perform("zoom", steps)


@mcp.tool()
def gt_recover_session(pid: int | None = None) -> dict:
    """Claim an automation PID after its previous server exited. Supply PID if multiple exist."""
    global session
    if pid is None and session.running():
        return session.status()
    session = Session()
    if pid is None:
        choices = list(records())
        if len(choices) != 1:
            raise RuntimeError("Specify one PID from gt_list_instances")
        pid = choices[0]
    if pid in clients and clients[pid].running():
        return gt_select_instance(pid)
    result = session.recover(pid)
    clients[pid] = session
    return result


@mcp.tool()
def gt_status() -> dict:
    """Report the selected client. Use gt_list_instances to see other games."""
    return session.status()


@mcp.tool()
def gt_list_profiles() -> dict:
    """Saved private profiles, newest first. No save contents are returned."""
    live = {m.get("profile"): pid for pid, m in records().items()}
    profiles = []
    for save in instance_dir().glob("*/Growtopia/save.dat"):
        try:
            root = profile_dir(save.parents[1].name)
        except ValueError:
            continue
        profiles.append(
            {
                "profile_id": root.name,
                "pid": live.get(str(root)),
                "modified": save.stat().st_mtime,
            }
        )
    return {"profiles": sorted(profiles, key=lambda p: p["modified"], reverse=True)}


@mcp.tool()
def gt_launch(new_instance: bool = False, profile_id: str | None = None) -> dict:
    """Launch and select an isolated client. Set new_instance=true to add another alongside the selected one."""
    global session
    if not new_instance and session.running():
        if profile_id and Path(session.profile or "").name != profile_id:
            raise RuntimeError("Use new_instance=true for a different profile")
        return session.status()
    session = Session()
    try:
        return session.launch(profile_id) if profile_id else session.launch()
    finally:
        if session.running():
            clients[session.child.pid] = session


@mcp.tool()
def gt_screenshot() -> Image:
    """Optional visual diagnostic only. Actions and screen state never use this image."""
    return Image(data=session.screenshot(), format="png")


@mcp.tool()
def gt_get_player() -> dict:
    """Sample native avatar pixel position, grounded flag and map dimensions."""
    return session.target()[1].player()


@mcp.tool()
def gt_get_inventory() -> dict:
    """Read inventory GUI records. These are layout entries, not stack quantities."""
    return session.target()[1].inventory()


@mcp.tool()
def gt_inventory_panel() -> dict:
    """Read the inventory tap target and actual panel Y. Dragging may override the target."""
    return invoke(session, "panel")["result"]


@mcp.tool()
def gt_toggle_inventory() -> dict:
    """Invoke the TEST inventory handle callback once and sample its animation."""
    before = perform("toggleInventory")
    time.sleep(0.35)
    return {"before": before, "after": gt_inventory_panel()}


@mcp.tool()
def gt_get_stacks() -> dict:
    """Read selected item, capacity, stack amounts and equipment flags."""
    return session.target()[1].stacks()


@mcp.tool()
def gt_get_tile(x: int, y: int) -> dict:
    """Read foreground, background and raw flags at zero-based map coordinates."""
    return session.target()[1].tile(x, y)


@mcp.tool()
def gt_get_camera() -> dict:
    """Read native TEST camera scale without changing it."""
    return invoke(session, "camera")["result"]


@mcp.tool()
def gt_get_objects() -> dict:
    """Read dropped items including IDs, positions, counts and ticks."""
    return session.target()[1].objects()


@mcp.tool()
def gt_wait_for_state(
    state: Literal["world_loaded", "no_valid_world"], timeout_ms: int = 5000
) -> dict:
    """Wait for the specified native map state. This does not identify menus or overlays."""
    if not 1 <= timeout_ms <= 30000:
        raise ValueError("Expected 1..30000 ms")
    deadline = time.monotonic() + timeout_ms / 1000
    while True:
        info = session.status()
        if not info["owned"]:
            raise RuntimeError("No owned client")
        if info["state"] == state:
            return info
        if time.monotonic() >= deadline:
            raise TimeoutError(f"Last status: {info}")
        time.sleep(0.1)


@mcp.tool()
def gt_record_state(duration_ms: int = 1000, interval_ms: int = 50) -> dict:
    """Record timestamped player samples, up to 500 intervals and 10 seconds."""
    if not (10 <= interval_ms <= duration_ms <= min(10000, interval_ms * 500)):
        raise ValueError("Invalid sampling interval or duration")
    _, snap = session.target()
    samples = []
    start = time.monotonic()
    for t in range(0, duration_ms + 1, interval_ms):
        time.sleep(max(0, start + t / 1000 - time.monotonic()))
        samples.append(
            dict(ms=round((time.monotonic() - start) * 1000, 3), **snap.player())
        )
    return {"samples": samples}


if __name__ == "__main__":
    mcp.run(transport="stdio")
