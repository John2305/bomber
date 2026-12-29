"""Things that move or are picked up: bombs, items, fire and pollen, sparks."""
from clay import *

A_ = np.arctan2(X, Z)

# ---------------------------------------------------------------- the bomb: a coconut with a fuse, three steps of heat
def coconut(name, size, shell, crack, mouth, note):
    cy = size + 0.4
    d = np.sqrt((X / size) ** 2 + ((Y - cy) / (size * 1.02)) ** 2 + (Z / size) ** 2)
    g = Clay("main", (0, 0, 0))
    hair = 0.5 + 0.5 * np.sin(A_ * 13 + np.sin(Y * 0.8) * 1.2)
    g.add(d <= 1, pick(0.62 * hair + 0.5 * noise(91, X, Y / 3, Z), shell[0], 0.30, shell[1], 0.74, shell[2]))
    if crack:
        lines = abs(np.sin(A_ * 2.5 + np.sin(Y * 1.1 + A_ * 2) * 0.55)) < crack
        g.paint((d > 0.8) & lines & (Y > 2) & (Y < 2 * cy - 3), "X" if crack > 0.2 else "Z")
    # tied round with pale cord: nobody takes it for a stump, and a cold bomb still shows on dark ground
    cord = (abs(Y - cy + 0.6) < 1.1) | ((abs(X) < 1.1) | (abs(Z) < 1.1)) & (Y > cy)
    g.paint((d > 0.86) & cord, "w")
    # the lid is cut off: a ring of white flesh round the fuse, seen best from above
    g.cut((Y > 2 * cy - 2.4))
    g.paint((Y > 2 * cy - 3.4) & (R < size * 0.62), "w")
    g.paint((Y > 2 * cy - 3.4) & (R < 1.6), "D")
    # three dots, like a small startled face: eyes above the cord, a mouth below that opens as it heats
    g.picture(["kk..kk", "kk..kk"], -3, int(cy + 3))
    g.picture({1: ["kk"], 2: ["kkkk", ".kk."], 3: ["kkkk", "kkkk"]}[mouth], {1: -1, 2: -2, 3: -2}[mouth], int(cy - 2))
    fuse = Clay("fuse", (0, 2 * cy - 3, 0), "main")
    top = 2 * cy - 3
    fuse.add(tube([(0, top - 1, 0), (0.3, top + 3.0, 0.2), (2.8, top + 5.6, 1.0)], (0.95, 0.95, 0.95)), pick(np.floor(Y * 0.7 + X * 0.7) % 2, "v", 0.5, {1: "E", 2: "Y", 3: "V"}[mouth]))
    model = build(name, [g, fuse], note)
    write(model)


coconut("bomb_1", 8.4, "EFG", 0, 1, "bomb 1: a coconut with a fuse, calm. Put `spark` at the end of the fuse.")
coconut("bomb_2", 9.0, "DaE", 0.17, 2, "bomb 2: the same one, swollen and red. Second third of the fuse time.")
coconut("bomb_3", 9.8, "Zbc", 0.26, 3, "bomb 3: glowing through the cracks. The last third.")

# ---------------------------------------------------------------- the quick bomb: a pale green seed pod, pointed and ribbed
def pod(name, size, open_, note):
    g = Clay("main", (0, 0, 0))
    cy = size * 0.95 + 1
    rib = abs(np.cos(A_ * 2.5))
    t = (Y - 1) / (size * 2.15)
    wide = size * np.clip(np.sin(np.pi * np.clip(t, 0, 1) ** 0.72), 0, 1) ** 0.8 * (0.70 + 0.30 * rib)
    g.add((R < wide) & (t > 0) & (t < 1), pick(rib + 0.18 * noise(95), "R", 0.34, "Q", 0.90, "w"))
    if open_:  # the ribs part and the light inside shows
        g.cut((rib < 0.34) & (t > 0.18) & (t < 0.86) & (R > wide - 1.4))
        g.paint((rib < 0.40) & (t > 0.16) & (t < 0.88) & (R < wide - 0.8), "W")
        g.paint((rib > 0.93) & (t > 0.3), "w")
    for i in range(5):  # sepals curling out at the foot
        a = i * 1.25664 + 0.63
        g.add(tube([(0, 1.2, 0), (size * 0.72 * np.sin(a), 1.4, size * 0.72 * np.cos(a)), (size * 1.18 * np.sin(a), 4.2, size * 1.18 * np.cos(a))], (1.4, 1.5, 0.6)) & (Y > 0), pick(Y, "B", 2, "C"))
    tip = Clay("fuse", (0, size * 2.0, 0), "main")
    tip.add(tube([(0, size * 1.95, 0), (-0.6, size * 2.15 + 2.4, 0.2)], (0.9, 0.7)), "C")
    for a in range(6):
        tip.dots([(int(np.floor(-0.6 + 2.2 * np.sin(a * 1.047))), int(size * 2.15 + 3 + (a % 2)), int(np.floor(0.2 + 2.2 * np.cos(a * 1.047))))], "w")
    write(build(name, [g, tip], note))


pod("pod_1", 8.2, 0, "pod 1: the quick bomb that hurts nobody. A pale green ribbed pod with a tuft on top.")
pod("pod_2", 9.0, 1, "pod 2: the same one just before it bursts, light showing between the ribs.")

g = Clay("spark", (0, 0, 0))
g.add(ball(0, 0, 0, 1.2, 1.2, 1.2), "W")
g.dots([(2, 0, 0), (-3, -1, 0), (0, 2, -1), (0, -1, 2), (-1, 0, -3), (1, -3, 0)], "X").dots([(3, 1, 1), (-3, 2, 1), (2, -2, -2)], "Y")
single("spark", g, "spark: sits on the end of a burning fuse. Turn it by a random quarter every 3 ticks.")

# ---------------------------------------------------------------- items, all floating over the same gold ring
g = Clay("halo", (0, 0, 0))
g.add((abs(R - 8.4) < 0.8) & (Y > 0) & (Y < 1) & (abs(np.sin(A_ * 4)) > 0.30), "y")
single("halo", g, "halo: gold ring on the ground under every item. Turns slowly; tells items from bombs.")

# They face forward here and stand straight, which keeps the cubes tidy; the clip `item` tips them back.
PLUS = ["..kkkk..", "..kwwk..", "kkkwwkkk", "kwwwwwwk", "kwwwwwwk", "kkkwwkkk", "..kwwk..", "..kkkk.."]
plus = Clay("main", (0, 11, 0))
plus.picture(PLUS, 4, 20, z=3).picture([r.replace("w", "k") for r in PLUS], 4, 20, z=2)
nut = Clay("nut", (-2.5, 9.5, 0), "main")  # the same coconut as on the ground, smaller, the fuse not lit; the clip keeps it upright
dx, dy = X + 2.5, Y - 9.5
d = np.sqrt(dx ** 2 + dy ** 2 + Z ** 2) / 6.6
turn_ = np.arctan2(dx, Z)
nut.add((d < 1) & (Y < 14), pick(0.62 * (0.5 + 0.5 * np.sin(turn_ * 11)) + 0.5 * noise(97), "E", 0.30, "F", 0.74, "G"))
nut.paint((d > 0.78) & ((abs(Y - 9.5) < 1.1) | ((abs(dx) < 0.8) | (abs(Z) < 1.1)) & (Y > 9)), "w")
nut.paint((Y > 13) & (np.hypot(dx, Z) < 4.6), "w").paint((Y > 13) & (np.hypot(dx, Z) < 1.2), "D")
nut.add(tube([(-2.5, 13, 0), (-2.2, 16, 0.2), (-0.4, 18, 0.8)], (0.95, 0.95, 0.9)), pick(np.floor(Y * 0.7 + X * 0.7) % 2, "v", 0.5, "E"))
write(build("item_bomb", [plus, nut], "item bomb: a small coconut, fuse not lit, with a plus. One more bomb."))

g = Clay("item_fire", (0, 11, 0))  # chili
g.add(tube([(-3.4, 16.0, 0), (-1.0, 14.6, 0), (1.6, 11.6, 0), (2.8, 8.0, 0), (2.0, 4.4, 0), (-0.4, 2.0, 0)], (3.0, 3.6, 3.5, 2.8, 1.9, 0.7)), "V")
g.paint((X > curve(Y, (2, 0), (5, 2.6), (9, 4.0), (12, 3.4), (16, 0.6))) | (Z < -1.6), "r")
g.picture(["tt...", ".tw..", "..t..", "..t.."], -3, 15)
g.add(tube([(-3.8, 17.2, 0), (-4.2, 19.0, 0), (-2.6, 21.2, 0)], (2.6, 1.3, 1.0)), pick(X + noise(98), "B", -3.4, "C"))
single("item_fire", g, "item fire: a red chili. Fire reaches one tile further.")

g = Clay("item_speed", (0, 11, 0))  # feather
s_ = (Y - 1) * 0.86 + (X + 5) * 0.50                       # along the quill
c_ = -(Y - 1) * 0.50 + (X + 5) * 0.86 + 0.016 * (s_ - 11) ** 2 - 1.0
broad = np.interp(s_, (5, 7, 11, 16, 20, 22.6), (0.6, 3.4, 5.0, 4.4, 2.6, 0.4))
slit = (np.floor(s_ + abs(c_) * 0.9) % 6 == 0) & (abs(c_) > 2.6)
g.add((s_ > 5) & (s_ < 22.6) & (abs(c_) < broad) & (Z > -1.2 + 0.04 * c_ ** 2) & (Z < 1.2 - 0.02 * c_ ** 2) & ~slit, pick(s_ + abs(c_) * 0.7, "S", 10.0, "I", 17.0, "K"))
g.paint((abs(c_) > broad - 1.2) & (s_ > 9), "J")
g.add((s_ > -1) & (s_ < 19) & (abs(c_) < 0.8) & (Z > -1) & (Z < 2), "w")
g.cut(Y < 0)
single("item_speed", g, "item speed: a sky-blue feather. Walk faster.")

# ---------------------------------------------------------------- fire: pointed tongues over a hot floor
def tongues(g, spots, seed, flick=0.0, tones="WXYZ"):
    """spots = (x, z, radius, height). Every tongue runs from yellow at the foot to red at the point."""
    for i, (x, z, r, h) in enumerate(spots):
        bend = np.sin(i * 2.4 + flick) * 0.10
        t = np.clip(Y / h, 0, 1)
        fat = r * np.where(t < 0.25, 0.82 + 0.72 * t, 1.0 - (t - 0.25) / 0.75 * 0.92)
        cx = x + bend * Y + 0.6 * np.sin(Y * 0.55 + i + flick)
        cz = z + 0.5 * np.cos(Y * 0.6 + i * 1.7 + flick)
        q = np.hypot(X - cx, Z - cz)
        m = (q < fat) & (Y > 0) & (Y < h)
        side_ = 0.10 * np.sin(np.arctan2(X - cx, Z - cz) * 3 + i)
        colour = pick(t + side_, tones[0], 0.10, tones[1], 0.36, tones[2], 0.70, tones[3])
        g.under(m, colour)


def floor_of(g, reach, seed):
    """What glows between the tongues."""
    ragged = 0.8 * soft(seed, 3) + 0.2 * noise(seed, X, Z * 0, Z)
    g.under((Y > 0) & (Y < 1 + (ragged > 0.55)) & (reach < 1), pick(reach + 0.35 * (ragged - 0.5), "W", 0.50, "X", 0.82, "Y"))


CORE = [(0, 0, 4.4, 20), (-5.6, -4.6, 3.1, 14), (5.4, -5, 3.0, 15), (-5.4, 5.0, 3.0, 11), (5.8, 4.8, 3.1, 12), (0, 8, 2.4, 9), (0.4, -8, 2.5, 12), (-9, 0.4, 2.3, 9), (9, 0.2, 2.3, 10)]
ARM = [(-8.6, -0.6, 3.4, 13), (-2.6, -2.4, 3.5, 16), (3.4, 1.4, 3.4, 13), (9, -1, 3.2, 14), (-5.6, 5.4, 2.6, 9), (0.4, 7, 2.4, 8), (6.6, 6.6, 2.4, 9), (-7, -7, 2.4, 10), (2.6, -7, 2.5, 11), (-10, 6.6, 1.8, 6), (8.6, -7.4, 2.0, 8)]
END = [(-9, -0.4, 3.4, 13), (-3.4, -1.6, 3.4, 15), (2.0, 1.2, 3.1, 11), (6.2, -0.8, 2.5, 8), (9.6, 0.4, 1.6, 5), (-6.4, 5.6, 2.5, 9), (-0.8, 6, 2.1, 7), (-7, -6.6, 2.5, 10), (-0.6, -6.6, 2.3, 8)]
for flick, tag in ((0.0, "a"), (2.1, "b")):
    for part, spots_ in (("core", CORE), ("arm", ARM), ("end", END)):
        g = Clay("main", (0, 0, 0))
        jig = [(x + (0.8 * np.sin(i * 3.1 + flick * 5) if i else 0), z + np.cos(i * 2.3 + flick * 5) * 0.8, r, h * (1 + 0.16 * np.sin(i * 1.9 + flick * 3))) for i, (x, z, r, h) in enumerate(spots_)]
        tongues(g, jig, 100, flick)
        reach = {"core": R / 11.6, "arm": abs(Z) / (10.4 + np.sin(X * 0.8 + flick)), "end": np.hypot(np.maximum(X + 4, 0) / 15, Z / 10.4)}[part]
        floor_of(g, reach, 101)
        g.cut(abs(X) > 12).cut(abs(Z) > 12)
        single("fire_%s_%s" % (part, tag), g, {"core": "fire core %s: the tile where the bomb stood.", "arm": "fire arm %s: a tile the blast runs through, along x. Turn it for up and down.",
                                             "end": "fire end %s: the last tile, thinning out towards +x."}[part] % tag)

for name, r, h in (("flame_s", 2.0, 6), ("flame_m", 3.2, 10), ("flame_l", 4.6, 16)):
    g = Clay("main", (0, 0, 0))
    tongues(g, [(0, 0, r, h)] + ([(r * 0.7, r * 0.4, r * 0.6, h * 0.55), (-r * 0.7, -r * 0.2, r * 0.6, h * 0.62)] if r > 2.5 else []), 120)
    single(name, g, name.replace("_", " ") + ": a single tongue, for burning boxes and leftovers.")
g = Clay("main", (0, 0, 0)); g.add(box(-1, 0, 0, 1, -1, 0), "X").dots([(-1, 1, -1), (0, 0, 0)], "Y")
single("ember", g, "ember: a small glowing cube to throw about.")

# ---------------------------------------------------------------- pollen: round puffs, no points
rng = np.random.default_rng(5)


def puffs(spots_, seed):
    g = Clay("main", (0, 0, 0))
    for i, (x, y, z, r) in enumerate(spots_):
        b = ball(x, y, z, r, r * 0.9, r)
        h = (Y - y) / r * 0.5 + 0.5
        g.under(b & (Y > 0), pick(h * 0.80 + 0.26 * noise(seed + i), "R", 0.46, "Q", 0.84, "w"))
    return g.cut(abs(X) > 12).cut(abs(Z) > 12)


for flick, tag in ((0.0, "a"), (1.3, "b")):
    def w_(i, a=0.7): return a * np.sin(i * 2.7 + flick * 3)
    core = [(0, 6.5, 0, 6.0)] + [(7.6 * np.cos(i * 0.785), 3.8 + w_(i), 7.6 * np.sin(i * 0.785), 3.7 + w_(i, 0.4)) for i in range(8)]
    arm = [(-9 + 6 * i, 4.2 + w_(i), w_(i, 1.8), 4.4 + w_(i, 0.4)) for i in range(4)] + [(-7.5 + 5 * i, 2.8, (7 if j else -7) + w_(i), 2.9 + w_(i + j, 0.4)) for i in range(4) for j in (0, 1)]
    end = [(-9 + 5 * i, 4.2 - 0.6 * i + w_(i), w_(i, 1.2), 4.5 - 0.75 * i) for i in range(5)] + [(-8.5 + 5 * i, 2.6, (6.6 - 1.4 * i) * (1 if j else -1), 2.9 - 0.5 * i) for i in range(3) for j in (0, 1)]
    for part, spots_ in (("core", core), ("arm", arm), ("end", end)):
        g = puffs(spots_, 130)
        for k in range(9):  # grains hanging above
            x, z = rng.integers(-10, 10, 2)
            g.dots([(int(x), int(10 + (k * 5) % 7), int(z))], "WQ"[k % 2])
        single("pollen_%s_%s" % (part, tag), g, "pollen %s %s: like the fire of the same name, for the quick bomb. Hurts nobody." % (part, tag))
for name, r in (("puff_s", 1.8), ("puff_m", 3.0), ("puff_l", 4.6)):
    single(name, puffs([(0, r, 0, r)], 140), name.replace("_", " ") + ": a single ball of pollen.")
g = Clay("main", (0, 0, 0)); g.add(box(-1, 0, 0, 1, -1, 0), "Q").dots([(-1, 1, -1)], "W")
single("spore", g, "spore: a grain of pollen to throw about.")
