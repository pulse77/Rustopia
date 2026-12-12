"""Local stdio MCP for the patched Windows 2.994 private test client."""

import ctypes
import time
from typing import Literal

from mcp.server.fastmcp import FastMCP, Image

from client import Session

mcp = FastMCP("Growtopia 2.994")
session = Session()


@mcp.tool()
def gt_status() -> dict:
    """Discover protected clients or report this server's owned client and world state."""
    return session.status()


@mcp.tool()
def gt_launch() -> dict:
    """Start the pinned patched client only when no reference is running. Reuses own child."""
    return session.launch()


@mcp.tool()
def gt_screenshot() -> Image:
    """Return an owned client-area PNG. Inspect before input. Never automate authentication."""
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


@mcp.tool()
def gt_move(direction: Literal["left", "right"], duration_ms: int = 200) -> dict:
    """Post an arrow key for 20..2000 ms. Check position afterwards for actual movement."""
    return session.key(direction, duration_ms)


@mcp.tool()
def gt_jump() -> dict:
    """Post an Up arrow tap in a loaded world. Check grounded state afterwards."""
    return session.key("jump", 80)


@mcp.tool()
def gt_zoom(steps: int) -> dict:
    """Post signed wheel steps at the center of the game. Verify zoom with a screenshot."""
    return session.zoom(steps)


@mcp.tool()
def gt_title_button(
    button: Literal["play", "options"], width: int, height: int
) -> dict:
    """Only after visually confirming the settled title menu. Use current PNG dimensions."""
    if session.target()[1].world():
        raise RuntimeError("World loaded, refusing title action")
    # MainMenu button layout in title-client/src/render.rs. No login form interaction.
    y = 420 / 768 + 0.5 / 11
    if button == "options":
        y += 1 / 11 + 15 / 768
    return session.click(width // 2, round(height * y), width, height)


@mcp.tool()
def gt_back() -> dict:
    """Post Escape once. Inspect the next frame to verify the result."""
    return session.key("back", 60)


@mcp.tool()
def gt_click(x: int, y: int, width: int, height: int) -> dict:
    """Post one click using the latest PNG's client pixels and dimensions. No authentication."""
    return session.click(x, y, width, height)


if __name__ == "__main__":
    ctypes.windll.user32.SetProcessDpiAwarenessContext(-4)
    mcp.run(transport="stdio")
