"""Count 5.63 items whose texture has a *_icon sibling, and long hand items (flags2 0x10000).
Usage: python -I icon_sheet_census.py <game root containing game/ and cache/items.dat>"""
import os, sys, collections
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from read_hand_items import parse
root = sys.argv[1]
ver, items = parse(open(os.path.join(root, "cache", "items.dat"), "rb").read())
def icon(t):
    b, e = os.path.splitext(t)
    return os.path.isfile(os.path.join(root, "game", b + "_icon" + e))
with_icon = [it for it in items if it["texture"] and icon(it["texture"])]
by_ct = collections.Counter(it["clothing_type"] for it in with_icon)
print(f"items.dat v{ver}: {len(with_icon)} items use a sheet that has an _icon sibling; by clothing_type {dict(sorted(by_ct.items()))}")
hands = [it for it in items if it["clothing_type"] == 5 and it["action"] == 20]
print(f"hand items (action 20, clothing 5): {len(hands)}; with _icon sheet: {sum(icon(i['texture']) for i in hands if i['texture'])}")
longs = [it for it in items if it.get("flags2", 0) & 0x10000]
print(f"LONG_HAND_ITEM64x32 (flags2 0x10000): {len(longs)}; textures {sorted(collections.Counter(i['texture'] for i in longs).items())}")
print("examples:", [(i["id"], i["name"], i["texture"], i["tex_x"], i["tex_y"]) for i in longs[:6]])
ve = collections.Counter(i["visual_effect"] for i in hands)
print("hand-item visual effects:", dict(sorted(ve.items())))
