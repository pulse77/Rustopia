import h
W = []
def t(x, y, f, b=0): W.append(f"tile {x} {y} {f} {b} 0")
for y in range(17, 25):
    for x in range(40, 62): t(x, y, 0, 0)
t(50, 24, 6)
# floor, ceiling, left wall, right wall, floating, backed, platform, adjacent spikes
t(42, 24, 162)
t(44, 21, 2); t(44, 22, 162)
t(46, 22, 2); t(47, 22, 162)
t(49, 22, 162); t(50, 22, 2)
t(52, 22, 162)
t(54, 22, 162, 14); t(54, 21, 0, 14); t(54, 23, 0, 14)
t(56, 22, 162); t(56, 23, 102)
t(58, 21, 2); t(58, 22, 162); t(58, 23, 162)
t(52, 24, 4342); t(54, 24, 2008); t(56, 20, 608); t(56, 19, 2)
(h.HERE / "spike-scene.txt").write_text("\n".join(W))
h.control(*W, "cur 0", "pos 1600 770", wait=3)
s = h.session(); im = s.screenshot(); pass
open("spike-native.png","wb").write(im)
