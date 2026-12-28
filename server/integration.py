"""Run isolated server regressions against a compiled Rust test executable."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import time
import urllib.request


EXE = ".exe" if os.name == "nt" else ""


def app_data():
    """The folder that holds the installed Growtopia, by the server's own rule."""
    if os.name == "nt":
        return Path(os.environ["LOCALAPPDATA"])
    data = os.environ.get("XDG_DATA_HOME", "")
    return Path(data) if data.startswith("/") else Path.home() / ".local/share"


def run(server, client, root, case):
    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as udp:
        udp.bind(("127.0.0.1", 0))
        port = udp.getsockname()[1]
    with socket.socket() as tcp:
        tcp.bind(("127.0.0.1", 0))
        http = tcp.getsockname()[1]
    logs = root / case
    env = dict(os.environ, GT_FIXTURE_PORT=str(port),
               GT_FIXTURE_ITEMS=str(app_data() / "Growtopia/cache/items.dat"))
    if case.startswith("revised_server_"):
        env["GT_NATIVE_ENET"] = "1"
    else:
        env.pop("GT_NATIVE_ENET", None)
    args = [server, "--port", str(port), "--http-port", str(http),
            "--data", root / "data", "--capture-dir", logs,
            "--flat-worlds",  # fixtures need the fixed layout; generation is self-tested
            "--test-server", "--no-events"]  # test-only mod grants; random events only when forced
    if case == "a_war_balloon_colours_its_target":
        args += ["--balloon-warz", "war"]
    with subprocess.Popen(args, stdout=subprocess.DEVNULL) as process:
        try:
            deadline = time.monotonic() + 15
            while process.poll() is None and time.monotonic() < deadline:
                try:
                    with urllib.request.urlopen(
                        f"http://127.0.0.1:{http}/growtopia/server_data.php", timeout=1
                    ) as response:
                        assert f"port|{port}\n" in response.read().decode()
                    break
                except OSError:
                    time.sleep(0.1)
            else:
                raise RuntimeError("server failed to start")
            if case in ("account_create", "account_restore"):
                url = f"http://127.0.0.1:{http}/mock-auth/login"
                with urllib.request.urlopen(url, b"username=test1&password=testpass", timeout=3) as response:
                    token = json.load(response)["token"]
                subprocess.run([server.with_name("account-probe" + EXE), str(port), case.split("_")[1]],
                               input=token + "\n", text=True, check=True, timeout=15)
                print(f"{case} passed", flush=True)
                return
            result = subprocess.run([client, "--ignored", case], env=env, timeout=90,
                                    capture_output=True, text=True)
            print(result.stdout, flush=True)
            if result.returncode or "1 passed" not in result.stdout:
                raise RuntimeError(f"{case} failed or missing\n{result.stderr}")
        finally:
            for folder in logs.glob("session-*"):
                (folder / "stop-request").touch()
            try:
                process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                process.kill()
                raise
            if process.returncode:
                raise RuntimeError(f"server exited with status {process.returncode}")


failures = []


def attempt(server, client, root, case):
    try:
        run(server, client, root, case)
    except (RuntimeError, subprocess.SubprocessError, OSError) as error:
        failures.append(case)
        print(error, flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("client", type=Path)
    parser.add_argument("--server", type=Path,
                        default=Path(__file__).parent / f"build/growtopia-server{EXE}")
    parser.add_argument("--case", action="append")
    parser.add_argument("--jobs", type=int, default=4,
                        help="cases run at once; each has its own server, ports and data")
    options = parser.parse_args()
    cases = options.case or [
        "revised_server_loopback", "revised_server_uncached_catalog",
        "modern559_live_private_fixture_gameplay", "modern_trade_loopback", "owner_moderation_loopback",
        "side_systems_loopback", "curse_moves_player_to_hell", "a_pinata_arrives_and_takes_a_punch",
        "steam_and_fishing_messages_arrive", "a_pet_battle_between_players_runs",
        "a_war_balloon_colours_its_target",
        "surgery_robot_loopback",
        "modern_travel_loopback", "placed_special_tiles_loopback", "door_between_fixture_worlds",
        "gates_and_walk_in_portals", "catalog_special_tiles", "adventure_door_primary_click",
        "dialog_containers_loopback",
    ]
    if not all(case.isidentifier() for case in cases):
        parser.error("expected a test function name")
    # The cases of one group share a data folder and run in order.
    groups = [(case,) for case in cases]
    if not options.case:
        groups.append(("revised_server_before_restart", "revised_server_after_restart",
                       "account_create", "account_restore"))

    def run_group(group):
        with tempfile.TemporaryDirectory() as tmp:
            for case in group:
                attempt(options.server, options.client, Path(tmp), case)

    with ThreadPoolExecutor(options.jobs) as pool:
        list(pool.map(run_group, groups))
    print("failed: " + ", ".join(failures) if failures else "all cases passed", flush=True)
    raise SystemExit(bool(failures))
