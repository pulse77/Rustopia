"""Run the same scripted inputs on the original 5.63 client and on ours, then compare.

Run with tools/automation/.venv/Scripts/python.exe. See README.md.
"""
import argparse
import http.client
import importlib.util
import ipaddress
import json
import sys
import time
from pathlib import Path

import drivers
from compare import check_trace, compare_packets, compare_traces, joined_world, read_log

APPLY_SECONDS = 0.5  # For a scene change to reach the client over loopback.
SETTLE_SECONDS = 15
SETTLE_UPDATES = 10
TAIL_SECONDS = 0.5   # The last movement packet waits up to 200 ms and is repeated once.


class ScenarioError(Exception):
    """This scenario failed, but the client is still usable."""


def server_address(text):
    host, _, port = text.rpartition(":")
    try:
        loopback = ipaddress.IPv4Address(host).is_loopback and 0 < int(port) < 65536
    except ValueError:
        loopback = False
    if not loopback:
        raise argparse.ArgumentTypeError("needs a loopback IP:PORT such as 127.0.0.1:17246")
    return host, int(port)


def load_scenarios(path, names=()):
    path = Path(path).resolve()
    if str(path.parent) not in sys.path:
        sys.path.append(str(path.parent))    # scenario files share helpers
    spec = importlib.util.spec_from_file_location("parity_scenarios", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    unknown = set(names) - set(module.SCENARIOS)
    if unknown:
        raise ValueError(f"unknown scenarios: {', '.join(sorted(unknown))}")
    chosen = {n: module.SCENARIOS[n] for n in names or module.SCENARIOS}
    for name, scenario in chosen.items():
        check_scenario(name, scenario)
    return chosen


def check_scenario(name, scenario):
    if not name.replace("_", "").isalnum():
        raise ValueError(f"{name!r}: names use letters, digits and underscores")
    held, last = {}, 0
    for at, key, value in scenario["inputs"]:
        if not last <= at < scenario["updates"]:
            raise ValueError(f"{name}: input at update {at} is out of order or outside the run")
        last = at
        if key in ("left", "right", "jump"):
            if value not in (0, 1):
                raise ValueError(f"{name}: {key} must be 0 or 1")
            held[key] = value
        elif key not in ("select", "punch", "place"):
            raise ValueError(f"{name}: unknown input {key}")
    if any(held.values()):
        raise ValueError(f"{name}: a key is still down at the end and would leak into the next scenario")


class Control:
    """POST /parity/control on the private server."""

    def __init__(self, host, port):
        self.address = host, port

    def __call__(self, *lines):
        connection = http.client.HTTPConnection(*self.address, timeout=10)
        try:
            connection.request("POST", "/parity/control", "\n".join(lines) + "\n", {"Content-Type": "text/plain"})
            response = connection.getresponse()
            body = response.read().decode("utf-8", "replace")
        finally:
            connection.close()
        try:
            reply = json.loads(body)
        except ValueError:
            reply = {}
        if reply.get("ok") is not True:
            line = reply.get("line")
            where = f" at line {line}" if line is not None else ""
            raise RuntimeError(f"parity control{where}: {reply.get('error') or f'HTTP {response.status}'} "
                               "(was the server started with --parity-control?)")


class Traffic:
    """The part of the server's traffic.jsonl that one client wrote."""

    def __init__(self, path):
        path = Path(path)
        if path.is_dir():
            logs = sorted(path.glob("session-*/traffic.jsonl"), key=lambda p: p.stat().st_mtime)
            if not logs:
                raise ValueError(f"no session-*/traffic.jsonl in {path}")
            path = logs[-1]
        self.path = path
        self.start = self.end()

    def end(self):
        return self.path.stat().st_size

    def since(self, offset):
        return read_log(self.path, offset)

    def connection(self, world):
        joined = [r["connection_id"] for r in self.since(self.start) if joined_world(r) == world]
        if not joined:
            raise RuntimeError(f"no client entered {world} in {self.path.name}; is this the right server's log?")
        return joined[-1]




def puppeteer(control, world, packets):
    """Send [milliseconds, hex] movement packets of the second player on time."""
    start = time.monotonic()
    for at, packet in packets:
        time.sleep(max(0, start + at / 1000 - time.monotonic()))
        control(f"world {world}", "raw " + packet)


def play(driver, inputs, updates, during=None):
    """Run one script and return its trace. `during` runs once the script has started."""
    driver.script(inputs, updates)
    if during:
        during()
    # 50 ms per update is a third of the normal frame rate.
    result = drivers.wait(lambda: (r := driver.result()).get("done") and r, 10 + updates * 0.05, "script")
    if "trace" not in result:  # It left the world or lost the connection.
        raise RuntimeError(f"{driver.name} script: {result.get('error', 'no trace')}")
    return result["trace"]


def settle(driver, pos, place=lambda: None):
    """Wait until the avatar stands still at pos. `place` puts it there again: the server takes it
    back if a movement packet from before the teleport arrives late."""
    deadline = time.monotonic() + SETTLE_SECONDS
    time.sleep(APPLY_SECONDS)
    while True:
        trace = play(driver, [], SETTLE_UPDATES)
        try:
            check_trace(trace, [], SETTLE_UPDATES)
        except ValueError as error:
            raise ScenarioError(f"while settling: {error}") from None
        x = trace["columns"].index("x")
        states = [row[x:x + 4] for row in trace["rows"]]
        if any(v is None for v in states[-1]):
            raise ScenarioError("the client cannot read its own position or velocity")
        # The game stores speeds as the difference of two floats, so 0 can read as a tiny number.
        still = all(s[:2] == states[0][:2] and abs(s[2]) < 0.1 and abs(s[3]) < 0.1 for s in states)
        if still and all(abs(a - b) < 0.5 for a, b in zip(states[0], pos)):
            return
        if still:
            place()
            time.sleep(APPLY_SECONDS)
        if time.monotonic() > deadline:
            raise ScenarioError(f"not at rest at {pos}; last x, y, vx, vy: {states[-1]}")


def run_client(driver, control, scenarios, out, traffic=None):
    """Record every scenario on one client. Returns the errors by scenario."""
    folder = Path(out) / driver.name
    folder.mkdir(parents=True, exist_ok=True)
    for name in scenarios:  # An old result must not pass for a new one.
        for old in (folder / f"{name}.json", folder / f"{name}.packets.jsonl", folder / f"{name}.json.invalid"):
            old.unlink(missing_ok=True)
    errors = {}
    # Fails here, before a client starts, if the server does not accept control lines.
    control(f"world {driver.world}", "clear")
    try:
        driver.launch()
        driver.enter_world(driver.world)
        connection = traffic and traffic.connection(driver.world)
        for name, scenario in scenarios.items():
            pos, inputs, updates = scenario["pos"], scenario["inputs"], scenario["updates"]
            control(f"world {driver.world}", "clear", *scenario["scene"], f"pos {pos[0]} {pos[1]}")
            try:
                settle(driver, pos, lambda: control(f"world {driver.world}", f"pos {pos[0]} {pos[1]}"))
                before = traffic and traffic.end()
                packets = scenario.get("packets")
                trace = play(driver, inputs, updates, packets and (lambda: puppeteer(control, driver.world, packets)))
                trace["scenario"] = name
                trace["meta"] = dict(trace.get("meta") or {}, scene=scenario["scene"], pos=pos, inputs=inputs)
                if packets:
                    trace["meta"]["packets"] = [packet for _, packet in packets]
                if getattr(driver, "sha256", None):
                    trace["meta"]["exe_sha256"] = driver.sha256
                if traffic:
                    time.sleep(TAIL_SECONDS)
                    sent = [r for r in traffic.since(before) if r.get("connection_id") == connection]
                    (folder / f"{name}.packets.jsonl").write_text(
                        "".join(json.dumps(r) + "\n" for r in sent), encoding="utf-8")
                try:
                    check_trace(trace, inputs, updates)
                except ValueError as error:
                    # Kept for diagnosis under a name that diff and pack do not pick up.
                    (folder / f"{name}.json.invalid").write_text(json.dumps(trace), encoding="utf-8")
                    raise ScenarioError(str(error)) from None
                (folder / f"{name}.json").write_text(json.dumps(trace), encoding="utf-8")
                print(f"{driver.name} {name}: {updates} updates")
            except ScenarioError as error:
                errors[name] = str(error)
                print(f"{driver.name} {name}: FAILED, {error}")
    finally:
        driver.close()
    return errors


def report(scenarios, out):
    """Compare what both clients recorded."""
    lines = []
    for name in scenarios:
        a, b = (Path(out) / client / f"{name}.json" for client in ("native", "rust"))
        if not (a.exists() and b.exists()):
            lines += [f"{name}: not compared, a trace is missing", ""]
            continue
        lines += compare_traces(read_trace(a), read_trace(b))[0]
        a, b = (Path(out) / client / f"{name}.packets.jsonl" for client in ("native", "rust"))
        if a.exists() and b.exists():
            lines += compare_packets(read_log(a), read_log(b), "native", "rust")[0]
        else:
            lines.append(" Packets not compared: run with --traffic")
        lines.append("")
    text = "\n".join(lines)
    (Path(out) / "report.txt").write_text(text, encoding="utf-8")
    return text


def read_trace(path):
    return json.loads(Path(path).read_text(encoding="utf-8"))


def pack(folder, target):
    """Join native traces into one fixture for the Rust replay test."""
    lines = []
    for path in sorted(Path(folder).glob("*.json")):
        trace = read_trace(path)
        check_trace(trace)
        if not str(trace.get("client")).startswith("native"):
            raise ValueError(f"{path.name} comes from {trace.get('client')}, not from the native client")
        body = dict(scene=trace["meta"]["scene"], pos=trace["meta"]["pos"],
                    **{k: trace[k] for k in ("columns", "start", "rows")})
        if "other" in trace:  # How another player is shown, for its own replay test.
            body = dict(scene=trace["meta"]["scene"], pos=trace["meta"]["pos"], packets=trace["meta"]["packets"],
                        **trace["other"])
        lines.append(json.dumps(trace["scenario"]) + ":" + json.dumps(body, separators=(",", ":")))
    if not lines:
        raise ValueError(f"no traces in {folder}")
    target = Path(target)
    target.parent.mkdir(parents=True, exist_ok=True)
    # Item types are added by hand (FORMAT.md); packing again keeps them.
    items = json.loads(target.read_text(encoding="utf-8")).get("items") if target.exists() else None
    head = '{"format":1,' + (f'"items":{json.dumps(items, separators=(",", ":"))},' if items else "")
    target.write_text(head + '"traces":{\n' + ",\n".join(lines) + "\n}}\n", encoding="utf-8", newline="\n")
    return len(lines)


def run(a):
    host, port = a.server
    scenarios = load_scenarios(a.scenarios, a.names)
    control = Control(host, a.http_port or port + 1)
    makers = {"native": lambda: drivers.Native(host, port), "rust": lambda: drivers.Rust(host, port, a.rust_exe)}
    errors = {}
    # One after the other: there is memory for one client at a time.
    for client in ("native", "rust") if a.client == "both" else (a.client,):
        traffic = Traffic(a.traffic) if a.traffic else None
        errors[client] = run_client(makers[client](), control, scenarios, a.out, traffic)
    if a.client == "both":
        print("\n" + report(scenarios, a.out))
    return int(any(errors.values()))


def main(argv=None):
    cli = argparse.ArgumentParser(description=__doc__)
    sub = cli.add_subparsers(dest="op", required=True)
    p = sub.add_parser("run", help="record scenarios, and compare them with --client both")
    p.add_argument("scenarios", help="Python file with SCENARIOS")
    p.add_argument("names", nargs="*", help="default: all")
    p.add_argument("--client", choices=("native", "rust", "both"), default="both")
    p.add_argument("--server", type=server_address, default="127.0.0.1:17246", metavar="IP:PORT")
    p.add_argument("--http-port", type=int, help="default: the server port plus one")
    p.add_argument("--traffic", help="the server's --capture-dir or a traffic.jsonl; adds the packet comparison")
    p.add_argument("--rust-exe", help="default: client/dist/growtopia-rs.exe")
    p.add_argument("--out", default=drivers.ROOT / "client/validation/parity-563", metavar="DIR")
    for name, text in (("diff", "compare two traces"), ("packets", "compare the packets two clients sent")):
        p = sub.add_parser(name, help=text)
        p.add_argument("a")
        p.add_argument("b")
    p = sub.add_parser("pack", help="join native traces for the Rust replay test")
    p.add_argument("folder")
    p.add_argument("target")
    a = cli.parse_args(argv)
    try:
        if a.op == "run":
            return run(a)
        if a.op == "pack":
            print(f"{pack(a.folder, a.target)} traces packed")
            return 0
        if a.op == "diff":
            lines, first = compare_traces(read_trace(a.a), read_trace(a.b))
            different = first is not None
        else:
            lines, different = compare_packets(read_log(a.a), read_log(a.b))
        print("\n".join(lines))
        return int(bool(different))
    except KeyboardInterrupt:
        print("Stopped.", file=sys.stderr)
        return 130
    except Exception as error:  # noqa: BLE001 - frida and socket errors have no common base.
        print(f"error: {type(error).__name__}: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
