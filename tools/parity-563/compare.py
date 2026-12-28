"""Compare two traces, or the packets two clients sent. Formats: FORMAT.md."""
import difflib
import json
import struct
from bisect import bisect_right

INPUTS = ["dt", "left", "right", "jump", "pressed"]
COLUMNS = INPUTS + ["x", "y", "vx", "vy", "rx", "ry", "ground", "facing_left"]

# --- Traces ---------------------------------------------------------------------------------

# Update N against update N. Positions are 32-bit floats, exact to 0.00025 px at x 3200, and one
# millisecond of gravity (1000 px/s2) is 1 px/s. These limits lie between rounding and that.
UPDATE_TOLERANCE = {"x": 0.01, "y": 0.01, "rx": 0.01, "ry": 0.01, "vx": 0.05, "vy": 0.05}
# Equal game time. The nearest updates of two runs can be one 17 ms frame apart: 7.65 px at the
# jump speed of 450 px/s, and 20.4 px/s at the walking acceleration of 1200 px/s2.
TIME_TOLERANCE = {"x": 8, "y": 8, "vx": 21, "vy": 21}
# Above this difference in average frame time the clients run at different rates.
DT_WARNING_MS = 0.5


def held_keys(inputs, updates):
    """left, right, jump and pressed for every update of a script."""
    held, rows = dict(left=0, right=0, jump=0), []
    for update in range(updates):
        before = held["jump"]
        for at, key, value in inputs:
            if at == update and key in held:
                held[key] = value
        rows.append([held["left"], held["right"], held["jump"], int(held["jump"] and not before)])
    return rows


def check_trace(trace, inputs=None, updates=None):
    """Raise ValueError unless the trace follows FORMAT.md and used the script's inputs."""
    columns, rows = trace.get("columns", []), trace.get("rows", [])
    if trace.get("format") != 1 or columns[:len(COLUMNS)] != COLUMNS:
        raise ValueError("not a format 1 trace with the expected columns")
    if len(trace.get("start", [])) != len(columns) - len(INPUTS):
        raise ValueError("start does not match the columns")
    if any(len(row) != len(columns) for row in rows):
        raise ValueError("a row does not match the columns")
    if updates is not None and len(rows) != updates:
        raise ValueError(f"{len(rows)} updates recorded, {updates} requested")
    if inputs is not None:
        for i, (row, want) in enumerate(zip(rows, held_keys(inputs, updates))):
            if any(got is not None and got != w for got, w in zip(row[1:5], want)):
                raise ValueError(f"update {i} used keys {row[1:5]} instead of {want} "
                                 "(left, right, jump, pressed)")


def _column(trace, name):
    i = trace["columns"].index(name)
    return [row[i] for row in trace["rows"]]


def _times(trace):
    total, out = 0, []
    for dt in _column(trace, "dt"):
        total += dt
        out.append(total)
    return out


def _summary(name, unit, samples, tolerance):
    """samples: (position, value A, value B, difference). One line for one column."""
    known = [s for s in samples if s[3] is not None]
    text = f"  {name:12}"
    if not known:
        return text + "no values to compare", None
    first = next((s for s in known if s[3] > tolerance), None)
    worst = max(known, key=lambda s: s[3])
    if first:
        text += (f"first at {unit} {first[0]}: {first[1]:g} / {first[2]:g}; "
                 f"largest {worst[3]:g} at {unit} {worst[0]}")
    else:
        text += f"same within {tolerance:g} (largest {worst[3]:g})"
    if len(known) < len(samples):
        text += f"; {len(samples) - len(known)} null skipped"
    return text, first and first[0]


def _by_update(a, b, name):
    rows = zip(_column(a, name), _column(b, name))
    return [(i, x, y, None if x is None or y is None else abs(x - y)) for i, (x, y) in enumerate(rows)]


def _by_time(a, b, name, smooth):
    """A's updates against B at the same game time."""
    ta, tb, vb, out = _times(a), _times(b), _column(b, name), []
    for t, x in zip(ta, _column(a, name)):
        if not tb or t < tb[0] or t > tb[-1]:
            continue
        i = bisect_right(tb, t) - 1
        j = min(i + 1, len(tb) - 1)
        if x is None or vb[i] is None or vb[j] is None:
            out.append((t, x, None, None))
        elif smooth:
            y = vb[i] + (vb[j] - vb[i]) * (t - tb[i]) / ((tb[j] - tb[i]) or 1)
            out.append((t, x, y, abs(x - y)))
        else:  # Velocity and on/off values jump, perhaps one update earlier or later.
            near = [v for v in vb[max(0, i - 1):j + 2] if v is not None]
            out.append((t, x, vb[i], max(0, min(near) - x, x - max(near))))
    return out


def compare_traces(a, b):
    """Return (lines, first differing update or None)."""
    check_trace(a)
    check_trace(b)
    lines = [f"{a.get('scenario', '?')}: A = {a.get('client')}, B = {b.get('client')}"]
    if a.get("scenario") != b.get("scenario"):
        lines.append(f"  WARNING: different scenarios ({a.get('scenario')} / {b.get('scenario')})")
    for trace in (a, b):
        meta = trace.get("meta") or {}
        if meta.get("frames_with_missed_updates"):
            lines.append(f"  WARNING: {trace.get('client')} missed updates in {meta['frames_with_missed_updates']}"
                         " frames; record it again")
        if meta.get("refused"):
            lines.append(f"  WARNING: {trace.get('client')} refused inputs: {meta['refused']}")
    na, nb = len(a["rows"]), len(b["rows"])
    if not na or not nb:
        return lines + ["  a trace has no updates"], 0
    first = []
    if na != nb:
        lines.append(f"  WARNING: {na} / {nb} updates; only the common ones are compared")
        first.append(min(na, nb))
    for i, (x, y) in enumerate(zip(a["rows"], b["rows"])):
        if any(p is not None and q is not None and p != q for p, q in zip(x[1:5], y[1:5])):
            lines.append(f"  WARNING: keys differ at update {i}: {x[1:5]} / {y[1:5]}")
            first.append(i)
            break
    names = a["columns"][len(INPUTS):]
    pairs = [(n, a["start"][i], b["start"][b["columns"].index(n) - len(INPUTS)])
             for i, n in enumerate(names) if n in b["columns"]]
    different = [f"{n} {x} / {y}" for n, x, y in pairs if x is not None and y is not None
                 and abs(x - y) > UPDATE_TOLERANCE.get(n, 0)]
    if different:
        lines.append("  WARNING: different start: " + ", ".join(different))
    same_dt = _column(a, "dt") == _column(b, "dt")
    mean = [sum(_column(t, "dt")) / len(t["rows"]) for t in (a, b)]
    lines.append(f"  average frame time {mean[0]:.2f} / {mean[1]:.2f} ms")
    if abs(mean[0] - mean[1]) > DT_WARNING_MS:
        lines.append("  WARNING: the clients ran at different rates; expect large differences below")
    lines.append(" By update (" + ("identical frame times" if same_dt else
                                  "AFFECTED BY FRAME TIME: dt differs between the runs") + "):")
    for name, _, _ in pairs:
        text, at = _summary(name, "update", _by_update(a, b, name), UPDATE_TOLERANCE.get(name, 0))
        lines.append(text)
        if at is not None:
            first.append(at)
    if not same_dt:
        # The remainders wrap at every pixel step, so a value between two updates means nothing.
        lines.append(" By game time in ms (AFFECTED BY FRAME TIME, one frame allowed; rx, ry left out):")
        for name in ("x", "y", "vx", "vy", "ground", "facing_left"):
            samples = _by_time(a, b, name, name in ("x", "y"))
            lines.append(_summary(name, "ms", samples, TIME_TOLERANCE.get(name, 0))[0])
        lines.append(" Keys follow update numbers, so their times drift apart too when the frame rates differ.")
        lines.append(" Neither table is the exact check. That is the Rust replay test fed with the packed"
                     " native trace, which uses the native frame times.")
    first = min(first, default=None)
    lines.append(f" First difference: {'none' if first is None else f'update {first}'}")
    return lines, first


# --- Packets --------------------------------------------------------------------------------

# The header after the 4-byte packet type. Same offsets in client/src/avatar.rs (state_packet),
# client/src/interaction.rs (request) and server/src/traffic_log.hpp (packet_decode).
HEADER = struct.Struct("<4B i i I f I 4f f 2i I")
STATE, PICKUP = 0, 11
NAMES = {STATE: "state", 3: "tile change", PICKUP: "pickup"}
# Subtypes that say nothing about behaviour. They are counted in the output.
IGNORED = {21: "ping reply", 25: "integrity report, sent by a hooked 2.994 client"}
# A changed state waits for the next 200 ms slot, and the slots of two runs are not in phase.
STATE_SLOT_S = 0.2
# Two runs of a 60-update walk at 310 px/s, with frames 1 ms apart, end 19 px from each other.
REST_PX = 20


def decode(record):
    """One traffic.jsonl packet as a dict. `key` holds the fields that must be equal."""
    raw = bytes.fromhex(record["raw_hex"])
    p = dict(seq=record.get("seq"), t=record.get("elapsed_us", 0) / 1e6, pos=None, vel=(0, 0), subtype=None)
    kind = struct.unpack_from("<I", raw)[0] if len(raw) >= 4 else None
    if kind == 4 and len(raw) >= 60:
        (sub, b5, b6, b7, _net, _second, flags, f20, value, x, y, vx, vy, f44, tx, ty,
         size) = HEADER.unpack_from(raw, 4)
        # The byte after the frame is never written by the client, so it is left out.
        extra = raw[60:60 + size].hex() if flags & 8 else ""
        if sub == PICKUP:
            value = "(object id)"
        p.update(subtype=sub, pos=(x, y), vel=(vx, vy),
                 key=(4, sub, b5, b6, b7, flags, repr(f20), value, repr(f44), tx, ty, extra),
                 text=f"type {sub} {NAMES.get(sub, '')} flags 0x{flags:x} bytes {b5},{b6},{b7} value {value} "
                      f"pos ({x:g}, {y:g}) vel ({vx:g}, {vy:g}) tile ({tx}, {ty})"
                      + (f" floats {f20:g}, {f44:g}" if f20 or f44 else "") + (f" data {extra}" if extra else ""))
    elif kind in (2, 3):
        # The original leaves the last byte, the terminator, unwritten: it can hold anything.
        text = raw[4:-1].rstrip(b"\0").decode("latin-1").strip()
        p.update(key=(kind, text), text=f"text {kind} {text!r}")
    else:
        p.update(key=(kind, raw.hex()), text=f"undecoded {raw.hex()}")
    return p


def read_log(path, offset=0):
    """traffic.jsonl records from a byte offset at the start of a line."""
    with open(path, "rb") as file:
        file.seek(offset)
        lines = file.read().split(b"\n")[:-1]  # The server may be writing the last one right now.
    return [json.loads(line) for line in lines if line.strip()]


def joined_world(record):
    """World name if this packet asks to enter one."""
    text = record.get("text", "")
    if record.get("direction") != "rx" or not text.startswith("action|join_request"):
        return None
    return next((line[5:].upper() for line in text.split("\n") if line.startswith("name|")), None)


def sent_packets(records):
    """Packets of one client after it last asked to enter a world. Returns (packets, notes)."""
    packets = [r for r in records if r.get("event") == "packet" and r.get("direction") == "rx"]
    notes, joins = [], [i for i, r in enumerate(packets) if joined_world(r)]
    if joins:
        packets = [r for r in packets[joins[-1]:]
                   if r.get("connection_id") == packets[joins[-1]].get("connection_id")][1:]
        notes.append("starts after the last join_request")
    elif len({r.get("connection_id") for r in packets}) > 1:
        raise ValueError("several clients and no join_request: cannot tell whose packets to compare")
    out, dropped = [], {}
    for p in map(decode, packets):
        if p["subtype"] in IGNORED:
            dropped[p["subtype"]] = dropped.get(p["subtype"], 0) + 1
        else:
            out.append(p)
    notes += [f"{n} x type {s} ignored ({IGNORED[s]})" for s, n in dropped.items()]
    return out, notes


def _groups(packets):
    """Consecutive movement packets with equal fields: how many there are depends on timing."""
    out = []
    for p in packets:
        if out and p["subtype"] == STATE and out[-1][-1]["key"] == p["key"]:
            out[-1].append(p)
        else:
            out.append([p])
    return out


def _moved(a, b):
    """Whether two packets with equal fields were sent from clearly different places."""
    if a["pos"] is None:
        return False
    allowed = REST_PX + STATE_SLOT_S * max(abs(v) for v in (*a["vel"], *b["vel"]))
    return not all(abs(p - q) <= allowed for p, q in zip(a["pos"], b["pos"]))


def compare_packets(a, b, label_a="A", label_b="B"):
    """a, b: traffic.jsonl records. Returns (lines, number of differences)."""
    (pa, notes_a), (pb, notes_b) = sent_packets(a), sent_packets(b)
    ga, gb = _groups(pa), _groups(pb)
    lines = [f" Packets sent: {label_a} {len(pa)} in {len(ga)} groups, {label_b} {len(pb)} in {len(gb)} groups"]
    lines += [f"  {who}: {note}" for who, notes in ((label_a, notes_a), (label_b, notes_b)) for note in notes]
    if not pa and not pb:
        return lines + ["  nothing to compare"], 0

    def show(who, group, at=0):
        return f"  {who}: " + (f"seq {group[at]['seq']} t {group[at]['t']:.3f}s {group[at]['text']}"
                               + (f" ({len(group)} in a row)" if len(group) > 1 else "") if group else "nothing")

    found = []
    matcher = difflib.SequenceMatcher(None, [g[0]["key"] for g in ga], [g[0]["key"] for g in gb], autojunk=False)
    for op, a0, a1, b0, b1 in matcher.get_opcodes():
        if op != "equal":
            found.append(("different or missing packet", ga[a0] if a0 < a1 else None, gb[b0] if b0 < b1 else None, 0))
            continue
        for x, y in zip(ga[a0:a1], gb[b0:b1]):
            for at in (0, -1):
                if _moved(x[at], y[at]):
                    found.append(("same packet, different place", x, y, at))
                    break
    if found:
        why, x, y, at = found[0]
        lines += [f"  First difference ({why}); {len(found)} in total:", show(label_a, x, at), show(label_b, y, at)]
    else:
        lines.append("  No difference in order and fields; positions agree within the timing allowance")
    return lines, len(found)
