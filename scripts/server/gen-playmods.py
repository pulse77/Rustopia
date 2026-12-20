"""Generate server/data/playmods.hpp from the playmod audit tables.

Source: docs/research/server-parity/playmods-store.md sections 1.4 (PlayModDB
rows), 1.5 (item -> playmod mapping) and 3.3 (gConsumables rows). All come
from the historical server export; item names are kept so the server can drop
entries whose id no longer names the same item in the installed items.dat.
"""
import re
import sys
from pathlib import Path

root = Path(__file__).resolve().parents[2]
doc = (root / "docs/research/server-parity/playmods-store.md").read_text(encoding="utf-8")


def section(start, end):
    return doc[doc.index(start):doc.index(end)]


def cstr(text):
    return '"' + text.replace("\\", "\\\\").replace('"', '\\"') + '"'


mods = {}
for line in section("### 1.4", "### 1.5").splitlines():
    cells = [c.strip() for c in line.strip().strip("|").split("|")]
    if len(cells) != 7 or not cells[0].isdigit():
        continue
    mod_id, name, duration, prio, effects, flags, messages = cells
    fields = dict(speed=0, water=0, gravity=0, knockback=0, dmg=0, punch=0, build=0, fx=0, fire=0,
                  skin=0xffffffff, sfx="")
    for part in filter(None, (p.strip() for p in effects.split(","))):
        m = re.fullmatch(r"(speed|water|gravity|knockback|dmg|punchRange|buildRange|fx)\s+([+-]?\d+(?:\.\d+)?)", part)
        if m:
            key = {"punchRange": "punch", "buildRange": "build"}.get(m[1], m[1])
            fields[key] = int(float(m[2]))  # Lightning Trails' +0.01 speed is handled in code
        elif m := re.fullmatch(r"fire\s+([+-]?\d+(?:\.\d+)?)", part):
            fields["fire"] = round(float(m[1]) * 100)
        elif m := re.fullmatch(r"skin\s+([0-9a-f]{8})", part):
            fields["skin"] = int(m[1], 16)
        elif m := re.fullmatch(r"sfx\s+(\S+\.wav)", part):
            fields["sfx"] = "audio/" + m[1]
        elif not re.fullmatch(r"B5[cd]", part):
            sys.exit(f"mod {mod_id}: unparsed effect {part!r}")
    # The doc writes "<on> / <off>"; either side may be empty.
    m = re.fullmatch(r"(.*?)\s*/\s*(.*)", messages)
    if not m or messages.count("/") != 1:
        sys.exit(f"mod {mod_id}: unparsed messages {messages!r}")
    mods[int(mod_id)] = dict(name=name, duration=int(duration or 0), prio=int(prio), flags=int(flags or "0", 16),
                             on=m[1].strip(), off=m[2].strip(), **fields)

grants = []        # worn clothing
item_mods = {}     # every granting item, including consumables (ItemInfo+0x88)
for line in section("### 1.5", "## 2.").splitlines():
    cells = [c.strip() for c in line.strip().strip("|").split("|")]
    if len(cells) != 2 or not cells[0][:1].isdigit():
        continue
    mod_id = int(cells[0].split()[0])
    for entry in cells[1].split(", "):
        m = re.fullmatch(r"(\d+) (.+?)( `\[(\w+)\]`)?", entry.strip())
        if not m:
            sys.exit(f"unparsed mapping entry: {entry!r}")
        item_mods[int(m[1])] = (m[2], mod_id)  # later assignments override earlier ones (doc 1.5)
        if not m[3]:
            grants.append((int(m[1]), m[2], mod_id))

by_item = {}
for item, name, mod in grants:
    by_item[item] = (name, mod)

# gConsumables (doc 3.3): lists "id Name (a=.., c=.., d=.., msg "...")" and
# combine tables "| item | need | result | flags a | fail msg | success msg |".
consumables = []
part = section("### 3.3", "## 4.")
blocks = re.split(r"\*\*eConsumableType (\d+)\*\* \(\d+ defs\)", part)
for kind, body in zip(blocks[1::2], blocks[2::2]):
    kind = int(kind)
    if kind == 14:
        continue  # terminator row
    rows = [l for l in body.splitlines() if l.startswith("| ") and l[2:3].isdigit()]
    if rows:
        for row in rows:
            cells = [c.strip() for c in row.strip().strip("|").split("|")]
            item, name = re.fullmatch(r"(\d+) (.+)", cells[0]).groups()
            result = re.fullmatch(r"(\d+) (.+)", cells[2]).groups()
            consumables.append(dict(item=int(item), name=name, type=kind, a=int(cells[3]), need=int(cells[1]),
                                    result=int(result[0]), result_name=result[1], value=0, msg="",
                                    fail=cells[4], success=cells[5]))
        continue
    text = " ".join(l.strip() for l in body.splitlines() if l.strip())
    for entry in text.split("; "):
        m = re.fullmatch(r"(\d+) (.+?) \((.*)\)", entry.strip())
        if not m:
            sys.exit(f"unparsed consumable entry: {entry!r}")
        args = m[3]
        msg = re.search(r'msg "(.*)"', args)
        nums = dict(re.findall(r"\b([acd])=(\d+)", args.split(" msg ")[0]))
        consumables.append(dict(item=int(m[1]), name=m[2], type=kind, a=int(nums.get("a", 0)),
                                need=int(nums.get("c", 0)), result=0, result_name="",
                                value=int(nums.get("d", 0)), msg=msg[1] if msg else "", fail="", success=""))
if len(consumables) != 247:
    sys.exit(f"expected 247 consumable rows, got {len(consumables)}")

out = ["// Generated by scripts/server/gen-playmods.py from docs/research/server-parity/playmods-store.md.",
       "// Historical server PlayModDB @007f2d70, HackInSpecialProperties @007719f0 and the",
       "// gConsumables initializer @00475430 (ConsumableDef @005cd490). Do not edit.",
       "#pragma once", "#include <cstdint>", "", "namespace playmods {",
       "// fire: fire damage multiplier add in hundredths. skin: 0xffffffff = none.",
       "// prio: KillWeakestSlot removal priority, 0 = never evicted.",
       "struct Mod { uint16_t id; const char* name; uint32_t duration, flags;",
       "    int16_t speed, water, gravity, knockback, damage, punch_range, build_range, punch_fx, fire;",
       "    uint8_t prio; uint32_t skin; const char* sound; const char* on; const char* off; };",
       "struct Grant { uint16_t item; const char* name; uint16_t mod; };",
       "// type: eConsumableType. target: ConsumableDef.a bits. mod: ItemInfo+0x88 playmod or 0.",
       "// need/result: combine count and product (types 1, 8, 10); for other types need is column c.",
       "// value: column d (grow-spray hours, hair-dye colour).",
       "struct Consumable { uint16_t item; const char* name; uint8_t type; uint16_t target, mod;",
       "    uint16_t need, result; const char* result_name; uint32_t value;",
       "    const char* refusal; const char* fail; const char* success; };",
       "inline constexpr Mod mods[] = {"]
for mod_id in sorted(mods):
    m = mods[mod_id]
    out.append(f"    {{{mod_id},{cstr(m['name'])},{m['duration']},0x{m['flags']:x},{m['speed']},{m['water']},"
               f"{m['gravity']},{m['knockback']},{m['dmg']},{m['punch']},{m['build']},{m['fx']},{m['fire']},"
               f"{m['prio']},0x{m['skin']:x},{cstr(m['sfx'])},{cstr(m['on'])},{cstr(m['off'])}}},")
out += ["};", "inline constexpr Grant clothing[] = {"]
for item in sorted(by_item):
    name, mod = by_item[item]
    if mod not in mods:
        sys.exit(f"item {item} grants unknown mod {mod}")
    out.append(f"    {{{item},{cstr(name)},{mod}}},")
out += ["};", "inline constexpr Consumable consumables[] = {"]
for c in consumables:
    mapped = item_mods.get(c["item"])
    if mapped and mapped[0] != c["name"]:
        sys.exit(f"consumable {c['item']} name mismatch {mapped[0]!r} / {c['name']!r}")
    mod = mapped[1] if mapped else 0
    if c["type"] == 2 and not mod:
        sys.exit(f"timed consumable {c['item']} has no playmod")
    out.append(f"    {{{c['item']},{cstr(c['name'])},{c['type']},{c['a']},{mod},{c['need']},{c['result']},"
               f"{cstr(c['result_name'])},{c['value']}u,{cstr(c['msg'])},{cstr(c['fail'])},{cstr(c['success'])}}},")
out += ["};",
        "inline const Mod* find(uint16_t id) {",
        "    for(const auto& mod:mods) if(mod.id==id) return &mod;",
        "    return nullptr;",
        "}",
        "} // namespace playmods", ""]
(root / "server/data/playmods.hpp").write_text("\n".join(out), encoding="utf-8", newline="\n")
print(f"{len(mods)} mods, {len(by_item)} clothing grants, {len(consumables)} consumables")
