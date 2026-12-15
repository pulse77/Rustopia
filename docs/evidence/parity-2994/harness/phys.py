"""Record native trajectories. Each scenario: fixture commands, then inputs at ms offsets."""
import h, json, sys, gzip, time
water = lambda xs, ys: [f"tile {x} {y} 0 0 1024" for y in ys for x in xs]
SETUP = water(range(56, 66), range(10, 25)) + [f"tile {x} {y} 6748 0 0" for y in range(8, 25) for x in range(70, 74)] \
    + [f"tile {x} {y} 7952 0 0" for y in range(8, 25) for x in range(76, 80)] + ["tile 96 24 4992 0 0"]
import struct
def params(s0=0, s1=0, swim=125., acc=1200., speed=250., grav=1000.):
    """Subtype 20 layout from Windows 1402468c8; net ID is filled in by the fixture."""
    b = bytearray(60); struct.pack_into("<IB3B", b, 0, 4, 20, 0, 128, 128); struct.pack_into("<i", b, 8, -1)
    struct.pack_into("<IfIffff", b, 4 + 0xc, s1, swim, s0, acc, 200., speed, grav)
    return "raw " + b.hex()
DJ = [params(2)]; OFF = [params()]
def wear(**slots):
    names = "hat shirt pants feet face hand back hair neck".split(); c = [0.] * 9
    for k, v in slots.items(): c[names.index(k)] = float(v)
    name = b"OnSetClothing"
    v = bytes([0, 2]) + struct.pack("<I", len(name)) + name
    for i in range(3): v += bytes([i + 1, 4]) + struct.pack("<3f", *c[i * 3:i * 3 + 3])
    v += bytes([4, 5]) + struct.pack("<I", 2190853119) + bytes([5, 4]) + struct.pack("<3f", 0, 0, 0)
    v = bytes([6]) + v; b = bytearray(60)
    struct.pack_into("<IB", b, 0, 4, 1); struct.pack_into("<i", b, 8, -1); struct.pack_into("<I", b, 16, 8)
    struct.pack_into("<I", b, 56, len(v)); return "raw " + (bytes(b) + v).hex()
BARE = [wear()]
def ground(item): return [f"tile {x} 25 {item} 14 0" for x in range(20, 40)]
def band(fg, flags, bg=0): return [f"tile {x} {y} {fg} {bg} {flags}" for y in range(20, 25) for x in range(22, 38)]
PLAIN = ground(2) + band(0, 0)
WALK = [[100,"right",1],[700,"right",0],[1000,"jump",1],[1250,"jump",0],[1300,"left",1],[1900,"left",0],[2100,"jump",1],[2110,"right",1],[2300,"jump",0],[2700,"right",0]]
FALL = [[100,"jump",1],[700,"jump",0],[800,"jump",1],[1500,"jump",0]]
SETUP += [f"tile {x} 15 2 0 0" for x in range(84, 89)] + ["tile 89 15 0 0 0"]
def mash(start, end, every, hold): return [e for t in range(start, end, every) for e in ([t, "jump", 1], [t + hold, "jump", 0])]
S = {
 # name: (before, [x,y], inputs, frames, after)
 "flat_walk_jump": ([], [1400, 770], [[100,"right",1],[500,"jump",1],[560,"jump",0],[1300,"right",0]], 130, []),
 "flat_held_jump": ([], [1400, 770], [[100,"jump",1],[900,"jump",0]], 90, []),
 "pool_sink": ([], [1920, 250], [], 150, []),
 "pool_strokes": ([], [1920, 300], mash(300, 2400, 330, 60), 170, []),
 "pool_mash": ([], [1920, 600], mash(200, 2400, 90, 45), 170, []),
 "pool_hold": ([], [1920, 500], [[200,"jump",1],[2000,"jump",0]], 150, []),
 "pool_swim_side": ([], [1860, 500], [[100,"right",1],[900,"right",0],[1200,"left",1],[2000,"left",0]] + [], 150, []),
 "pool_exit_side": ([], [2000, 400], [[100,"right",1],[300,"jump",1],[600,"jump",0],[1600,"right",0]], 130, []),
 "pool_floor_jump": ([], [1920, 770], [[300,"jump",1],[700,"jump",0],[900,"jump",1],[960,"jump",0]], 130, []),
 "pool_surface_leap": ([], [1920, 330], mash(100, 1800, 200, 120), 140, []),
 "mars_jump": (["cur 7"], [1400, 770], [[100,"jump",1],[1200,"jump",0],[1300,"jump",1],[1350,"jump",0]], 130, ["cur 0"]),
 "mars_pool": (["cur 7"], [1920, 500], [[300,"jump",1],[700,"jump",0]], 110, ["cur 0"]),
 "jammer_jumps": (["tile 96 24 4992 0 64"], [1400, 770], [[100,"jump",1],[700,"jump",0],[800,"jump",1],[900,"jump",0],[1000,"jump",1],[1500,"jump",0],[2100,"jump",1],[2200,"jump",0],[2600,"jump",1],[2650,"jump",0]], 260, ["tile 96 24 4992 0 0"]),
 "jammer_mars": (["tile 96 24 4992 0 64","cur 7"], [1400, 500], mash(400, 2500, 400, 100), 200, ["tile 96 24 4992 0 0","cur 0"]),
 "jammer_pool": (["tile 96 24 4992 0 64"], [1920, 500], mash(300, 2000, 300, 80), 150, ["tile 96 24 4992 0 0"]),
 "field_6748": ([], [2290, 600], mash(300, 2500, 350, 80), 190, []),
 "item_7952": ([], [2480, 600], mash(300, 2500, 350, 80), 190, []),
 "dj_flat": (DJ, [1400, 770], [[100,"jump",1],[160,"jump",0],[400,"jump",1],[460,"jump",0],[600,"jump",1],[650,"jump",0],[1500,"jump",1],[1550,"jump",0],[1650,"jump",1],[1700,"jump",0]], 150, OFF),
 "dj_pool": (DJ, [1920, 500], [[200,"jump",1],[260,"jump",0],[300,"jump",1],[360,"jump",0],[400,"jump",1],[460,"jump",0],[900,"jump",1],[960,"jump",0],[1000,"jump",1],[1050,"jump",0]], 110, OFF),
 "dj_jammer": (DJ+["tile 96 24 4992 0 64"], [1400, 770], [[100,"jump",1],[160,"jump",0],[250,"jump",1],[300,"jump",0],[400,"jump",1],[450,"jump",0],[900,"jump",1],[950,"jump",0]], 180, OFF+["tile 96 24 4992 0 0"]),
 "ledge_walkoff": ([], [2790, 450], [[100,"right",1]], 70, []),
 "dj_ledge_walkoff": (DJ, [2790, 450], [[100,"right",1]], 70, OFF),
 "params_pool": ([params(0,0,60.,900.,310.,700.)], [1870, 500], [[100,"right",1],[300,"jump",1],[400,"jump",0],[900,"right",0]], 110, OFF),
 "params_flat": ([params(0,0,60.,900.,310.,700.)], [1300, 770], [[100,"right",1],[900,"jump",1],[1200,"jump",0],[1600,"right",0]], 130, OFF),
 "cap_swim_a": ([], [1830, 330], [[50,"right",1],[2300,"right",0]], 150, []),
 "cap_swim_b": ([], [2060, 330], [[50,"left",1],[2300,"left",0]], 150, []),
 "cap_walk": ([], [400, 770], [[50,"right",1],[4500,"right",0]], 280, []),
 "ground_ice": (ground(440), [800, 770], WALK, 190, PLAIN),
 "ground_ice_skates": (ground(440)+[wear(feet=0x152a)], [800, 770], WALK, 100, PLAIN+BARE),
 "ground_mud": (ground(8300), [800, 770], WALK, 190, PLAIN),
 "ground_hay": (ground(5108), [800, 770], WALK, 190, PLAIN),
 "ground_snow": (ground(5396), [800, 770], WALK, 190, PLAIN),
 "ground_snowshoes": (ground(5396)+[wear(feet=0x152c)], [800, 770], WALK, 190, PLAIN+BARE),
 "fan_right": (band(2864, 0), [760, 770], [[900,"left",1],[1700,"left",0]], 150, PLAIN),
 "fan_left": (band(2864, 32), [1160, 770], [[900,"right",1],[1700,"right",0]], 150, PLAIN),
 "glue": (band(0, 2048), [800, 770], WALK, 190, PLAIN),
 "glue_background": (band(0, 2048, 14), [800, 770], WALK, 80, PLAIN),
 "glue_water": (band(0, 2048|1024), [800, 770], WALK, 190, PLAIN),
 "ghost": ([params(1)], [1400, 600], [[100,"right",1],[900,"right",0],[1000,"jump",1],[1400,"jump",0]], 120, OFF),
 "glide_parasol": ([wear(hand=0x3fc)], [1400, 200], FALL, 120, BARE),
 "glide_wings": ([wear(back=0x6f8, hand=0x3fc)], [1400, 200], FALL, 120, BARE),
 "glide_state": ([params(0, 0x40000)], [1400, 200], FALL, 120, OFF),
 "glide_water": ([wear(hand=0x3fc)], [1920, 200], FALL, 120, BARE),
 "glide_mars": ([wear(hand=0x3fc), "cur 7"], [1400, 200], FALL, 120, BARE+["cur 0"]),
 "floatie": ([wear(neck=0x682)], [1920, 200], [[1800,"jump",1],[1900,"jump",0]], 190, BARE),
 "water_wings": ([wear(hand=0x684)], [1920, 600], [[900,"jump",1],[1000,"jump",0]], 190, BARE),
 "board": ([wear(hand=4822)], [1920, 200], [[1200,"jump",1],[1300,"jump",0]], 320, BARE),
 "jet_ski": ([wear(feet=0x1d5e)], [1920, 200], [[1200,"jump",1],[1300,"jump",0]], 320, BARE),
}
def main(names):
    out = h.HERE / "traces"; out.mkdir(exist_ok=True)
    (h.HERE / "setup.json").write_text(json.dumps([c for c in SETUP if c[:4] == "tile"]))
    h.control(*SETUP, *PLAIN, *OFF, *BARE, "cur 0", wait=1); s = h.session(); a = h.Agent(s)
    try:
        for name in names or S:
            before, pos, inputs, frames, after = S[name]
            h.control(*before, f"pos {pos[0]} {pos[1]}", wait=0.03 if pos[1] < 760 else 0.6)
            rows = a.x.begin(sorted(inputs), frames)
            h.control(*after, "pos 1600 770", wait=0.5)
            (out / f"{name}.json").write_text(json.dumps({"name": name, "before": [c for c in before if c[:3] != "raw"], "pos": pos, "inputs": inputs, "rows": rows}))
            f = rows[0]; l = rows[-1]["a"]
            print(name, "start", round(f["b"]["x"],1), round(f["b"]["y"],1), "vy", f["b"]["vy"], "end", round(l["x"],1), round(l["y"],1), "wet", any(r["a"]["wet"] for r in rows), "dts", sorted({r["dt"] for r in rows}))
    finally: a.close()
if __name__ == "__main__": main(sys.argv[1:])
