"""The place: ground, border, pillars, everything that can be blown up, thorns."""
from clay import *


TILE = (abs(X) < 12) & (abs(Z) < 12)

# ---------------------------------------------------------------- ground, two cubes thick, top at height 0
for name, seed, (dark, mid, light) in (("ground_grass_a", 1, "123"), ("ground_grass_b", 2, "123"),
                                       ("ground_soil_a", 3, "456"), ("ground_soil_b", 4, "456")):
    g = Clay(name, (0, 0, 0))
    v = 0.88 * soft(seed, 6) + 0.12 * noise(seed, X, Z * 0, Z)
    v = 0.5 + (v - 0.5) * curve(R, (0, 0.55), (7, 0.7), (12, 1.15))
    g.add(TILE & (Y > -2) & (Y < 0), pick(v, dark, 0.31, mid, 0.70, light))
    rng = np.random.default_rng(seed)
    if "grass" in name:
        for _ in range(5):  # small tufts, kept away from the middle where people stand
            a, r = rng.random() * 6.283, 8 + rng.random() * 3
            x, z = int(np.cos(a) * r), int(np.sin(a) * r)
            g.dots([(x, 0, z), (x + 1, 0, z)], light)
            g.dots([(x, -1, z), (x - 1, -1, z), (x + 1, -1, z)], dark)
    else:
        for _ in range(4):
            x, z = rng.integers(-11, 10, 2)
            g.dots([(x, -1, z), (x + 1, -1, z), (x, -1, z + 1)], "7" if rng.random() < 0.5 else dark)
    single(name, g, name.replace("_", " ") + ": floor tile, 24 x 24, its top is height 0. Quiet on purpose.")

# ---------------------------------------------------------------- border
for name, seed in (("hedge_a", 11), ("hedge_b", 12), ("hedge_c", 13)):
    g = Clay(name, (0, 0, 0))
    rng = np.random.default_rng(seed)
    lump, high = np.full(X.shape, 0.35), np.full(X.shape, 4.6)
    for cx, cz in ((-9, -5), (-2, -6), (6, -5), (-6, 1.5), (2, 1), (10, 1), (-10, 6), (-2, 7), (6, 7)):
        cx, cz, r, h = cx + rng.uniform(-1, 1), cz + rng.uniform(-1, 1), rng.uniform(5.2, 6.6), rng.uniform(7.6, 10)
        d = np.hypot(X - cx, Z - cz) / r
        dome = h * np.sqrt(np.clip(1 - 0.75 * d ** 2, 0, 1)) * (d < 1.05)
        lump = np.where(dome > high, 1 - d * 0.72, lump)
        high = np.maximum(high, dome)
    top = high
    body = (abs(X) < 12) & (abs(Z) < 10.6 + 1.2 * np.sin(X * 0.9 + seed)) & (Y > 0) & (Y < top)
    g.add(body, pick(0.62 * lump + 0.30 * noise(seed) - 0.02 * (top - Y), "U", 0.24, "A", 0.70, "B"))
    skin_ = g.skin()
    if seed == 12:
        for x, z, c in ((-6, 3, "t"), (5, -2, "w"), (2, 6, "t")):
            y = int(top[x + 36, 0, z + 36])
            g.picture_top([".%s." % c, c + "y" + c, ".%s." % c], x - 1, z - 1)
    if seed == 13:
        g.add(ball(4, 1, 5, 6.5, 5.6, 6, 2.6) & (Y > 0), pick(Y + noise(5) * 2, "7", 3.2, "8", 5.6, "9"))
        g.paint(ball(4, 6, 3, 5, 1.8, 3) & (noise(6) > 0.3) & g.skin(), "B")
    single(name, g, name.replace("_", " ") + ": one piece of the low border, joins to the next one left and right.")

rock = Clay("rock", (0, 0, 0))
for cx, cz, r, h in ((-4, -3, 8.2, 11), (5, 4, 7, 8), (5.5, -6, 6, 7), (-6, 6.5, 5.4, 6)):
    b = ball(cx, 0, cz, r, h, r, 2.8) & (Y > 0) & TILE
    rock.add(b, pick(Y / h + 0.35 * soft(17, 4, True) + 0.12 * noise(8), "7", 0.52, "8", 1.02, "9"))
rock.paint(rock.skin() & (Y > 4) & (soft(23, 5, True) > 0.55), pick(noise(9), "A", 0.35, "B", 0.92, "C"))
single("border_rock", rock, "border rock: mossy stones for the corners of the border.")

# ---------------------------------------------------------------- pillars, never break
GLYPH = {
    "a": [".######.", "#......#", "#.####.#", "#.#..#.#", "#.#.##.#", "#.#....#", "#.######", "........"],  # a curl
    "b": ["...##...", "..#..#..", ".#....#.", "#..##..#", "#..##..#", ".#....#.", "..#..#..", "...##..."],  # an eye
    "c": ["#...#...", ".#.#.#.#", "..#...#.", "........", "#...#...", ".#.#.#.#", "..#...#.", "........"],  # waves
}
for kind, seed in (("a", 31), ("b", 32), ("c", 33)):
    g = Clay("pillar_" + kind, (0, 0, 0))
    edge = np.maximum(abs(X), abs(Z))
    corner = np.minimum(abs(X), abs(Z))
    def slab(half, lo, hi, cut=1):
        return (edge < half) & (edge + corner < 2 * half - cut) & (Y > lo) & (Y < hi)
    tone = 0.55 * soft(seed, 5, True) + 0.45 * noise(seed, X / 2, Y / 2, Z / 2)
    g.add(slab(11, 0, 2), pick(tone, "7", 0.42, "8"))
    g.add(slab(9, 2, 11), pick(tone, "7", 0.20, "8", 0.80, "9"))
    g.add(slab(11, 11, 14, 2), pick(tone + (Y > 13) * 0.25, "7", 0.22, "8", 0.66, "9"))
    g.paint((edge < 8) & (edge > 7) & (Y > 12), "7")                      # a groove round the top
    g.cut((edge < 8) & (edge > 7) & (Y > 13))
    for j, row in enumerate(GLYPH[kind]):                                  # carved on all four sides, one cube deep
        for i, c in enumerate(row):
            if c == "#":
                u, y = i - 4, 10 - j
                for x, z in ((u, 8), (-1 - u, -9), (8, -1 - u), (-9, u)):
                    g.g[x + 36, y + LOW, z + 36] = 0
                for x, z in ((u, 7), (-1 - u, -8), (7, -1 - u), (-8, u)):
                    g.g[x + 36, y + LOW, z + 36] = PAL.index["7"]
    for j, row in enumerate(GLYPH[kind]):                                  # and once more, larger, on the top
        for i, c in enumerate(row):
            if c == "#":
                g.g[i - 4 + 36, 13 + LOW, j - 4 + 36] = 0
                g.g[i - 4 + 36, 12 + LOW, j - 4 + 36] = PAL.index["7"]
    chips = g.skin() & (edge + corner > 18.4) & (noise(seed + 3, X / 2, Y / 2, Z / 2) > 0.80) & (Y > 2)
    g.cut(chips)
    # moss on top, running down over the edge
    moss = soft(seed + 7, 7)
    run = 14 - 6.5 * np.clip((moss - 0.52) * 3.5, 0, 1) * (0.55 + 0.45 * np.sin(X * 1.7 + Z * 2.1))
    g.paint(g.skin() & (((Y > 13) & (moss > 0.70)) | ((edge > 8.9) & (Y > run) & (moss > 0.56))),
            pick(0.5 * soft(seed + 9, 3, True) + 0.5 * noise(seed + 2), "A", 0.34, "B", 0.78, "C"))
    g.paint(g.skin() & (Y < 2.2 * noise(seed + 4, X / 2, Y * 0, Z / 2) + 0.6) & (edge > 10), "B")
    single("pillar_" + kind, g, "pillar %s: old mossy stone, carved on all four sides. Never breaks." % kind)

# ---------------------------------------------------------------- small trees
def leaves(seed, height=0.0):
    return pick(0.50 * soft(seed, 3.2, True) + 0.22 * noise(seed) + height, "A", 0.40, "B", 0.74, "C")

g = Clay("tree_a", (0, 0, 0))  # round crown in three cushions
g.add(tube([(0, 0, 0), (0.4, 8, 0)], (2.6, 2.0)), pick(noise(41, X, Y / 3, Z), "D", 0.3, "E", 0.8, "F"))
for a in range(4):
    g.add(tube([(0, 1.4, 0), (4.6 * np.cos(a * 1.57 + 0.6), 0.4, 4.6 * np.sin(a * 1.57 + 0.6))], (1.5, 0.8)) & (Y > 0), "D")
crown = np.zeros(X.shape, bool)
for cx, cy, cz, r in ((0, 12.4, 0, 7.4), (-5.4, 9.6, 3.2, 5.6), (5.2, 9.4, 3.8, 5.5), (4.8, 10.4, -5, 5.4), (-4.8, 10, -5.2, 5.4), (0, 8.4, 6, 4.8)):
    b = ball(cx, cy, cz, r, r * 0.86, r)
    g.add(b, leaves(43, (Y - cy) / r * 0.30 + 0.24))
g.cut(abs(X) > 11).cut(abs(Z) > 11)
for x, y, z in ((-6, 10, 8), (6, 12, 8), (1, 16, 5), (-3, 7, 10), (8, 9, 6), (-9, 10, 2), (3, 18, -1), (-6, 14, -4), (-2, 13, 7), (4, 8, 10)):
    k = np.nonzero(g.g[x + 36, y + LOW])[0]
    if len(k):
        g.g[x + 36, y + LOW, k[-1]] = PAL.index["v"]
single("tree_a", g, "tree a: a round bushy little tree with pale blossoms. Breaks.")

g = Clay("tree_b", (0, 0, 0))  # dwarf palm
for i in range(10):
    y = i + 0.5
    g.add(ball(0.12 * i, y, 0, 3.0 - 0.09 * i, 0.9, 3.0 - 0.09 * i), "E" if i % 3 else "F")
for i in range(8):
    a = np.radians(i * 45 + 12)
    out, side_ = (X - 1.1) * np.cos(a) + Z * np.sin(a), -(X - 1.1) * np.sin(a) + Z * np.cos(a)
    high = curve(out, (0, 12.4), (3, 15.8 + (i % 2)), (6.5, 15.2 + (i % 2)), (9.5, 11.6 + (i % 2)), (11.5, 7.0 + (i % 2)))
    broad = curve(out, (0, 0.8), (3, 1.6), (6.5, 2.3), (9.5, 1.9), (11.8, 0.5))
    frond = (out > 0) & (out < 11.8) & (abs(side_) < broad) & (abs(Y - high + 0.5 * abs(side_)) < 0.9 + 0.35 * (out > 8))
    g.add(frond, pick(np.where(abs(side_) < 0.75, 1.0, 0.5 + 0.35 * np.sin(out * 2.2)) - 0.12 * noise(48), "A", 0.30, "B", 0.80, "C"))
g.add(ball(1.1, 12.5, 0, 2.4, 2.4, 2.4), "B")
for x, z in ((3.4, 2.6), (-1.2, 3.2), (1.6, -3)):
    g.add(ball(x, 9.8, z, 1.8, 1.8, 1.8), "y")
g.cut(abs(X) > 12).cut(abs(Z) > 12)
single("tree_b", g, "tree b: a dwarf palm with golden fruit. Breaks.")

g = Clay("tree_c", (0, 0, 0))  # tiers, a flower on top
g.add(tube([(0, 0, 0), (0, 12, 0)], (2.4, 1.8)), pick(noise(45, X, Y / 3, Z), "D", 0.35, "E"))
for y0, rad, h, turn in ((2.4, 11.4, 4.2, 0.0), (7.2, 8.8, 4.0, 0.5), (11.8, 6.0, 3.8, 0.2)):
    a = np.arctan2(Z, X)
    out = rad * (0.84 + 0.16 * abs(np.cos(a * 3 + turn)))
    t = np.clip(R / out, 0, 1)
    top_ = y0 + h - 3.4 * t ** 2
    g.add((R < out) & (Y < top_) & (Y > top_ - 2.6) & (Y > 0), pick(0.30 * abs(np.cos(a * 3 + turn)) + 0.62 * t ** 2 + 0.12 * noise(46) + y0 * 0.026 - 0.08, "A", 0.36, "B", 0.78, "C"))
g.add(ball(0, 15.6, 0, 2.6, 2.0, 2.6), "B")
for i in range(5):
    a = i * 1.2566
    g.add(ball(2.5 * np.cos(a), 17.0, 2.5 * np.sin(a), 1.6, 1.0, 1.6), "t")
g.add(ball(0, 17.6, 0, 1.2, 1.2, 1.2), "y")
single("tree_c", g, "tree c: leaves in three tiers and a pink flower on top. Breaks.")

# ---------------------------------------------------------------- broken logs
g = Clay("log_a", (0, 0, 0))  # lying down
turn_ = np.radians(28)
AL, AC = X * np.cos(turn_) + Z * np.sin(turn_), -X * np.sin(turn_) + Z * np.cos(turn_)
rr = np.hypot(Y - 7.4, AC)
ang = np.degrees(np.arctan2(Y - 7.4, AC))
bark = 7.3 + 0.45 * np.sin(np.radians(ang) * 9) + 0.3 * soft(51, 4, True)
g.add((rr < bark) & (abs(AL) < 11.4) & (Y > 0), pick(0.5 + 0.5 * np.sin(np.radians(ang) * 9) + 0.3 * noise(53, X / 4, Y, Z), "D", 0.38, "E", 0.95, "F"))
cut_ = (abs(AL) > 9.8) & (rr < 5.8)
g.cut(cut_ & (abs(AL) > 10.6))
g.paint((abs(AL) > 9.2) & (rr < 5.8), pick(np.sin(rr * 2.3) + 0.2, "F", 0.0, "G"))
g.paint(g.skin() & (Y > 11) & (soft(54, 5) > 0.55), pick(noise(55), "A", 0.3, "B", 0.8, "C"))
g.add(tube([(5.6, 12, -2), (6.4, 16.4, -3)], (2.1, 1.6)), pick(noise(56), "D", 0.4, "E")).paint(ball(6.6, 17, -3, 2.2, 1.2, 2.2), "G")
for x, z, h in ((-1.5, 5.4, 12.6), (-6.5, 1.4, 16)):
    g.add(tube([(x, h - 4, z), (x, h, z)], (0.9, 0.9)), "v").add(ball(x, h + 0.4, z, 2.8, 1.8, 2.8) & (Y > h - 0.4), pick(np.hypot(X - x, Z - z), "G", 1.7, "F"))
    g.dots([(int(np.floor(x)), int(h + 1), int(np.floor(z))), (int(np.floor(x)) - 1, int(h + 0.4), int(np.floor(z)) + 1), (int(np.floor(x)) + 1, int(h + 0.4), int(np.floor(z)) - 1)], "v")
g.cut(abs(X) > 12).cut(abs(Z) > 12)
single("log_a", g, "log a: a fallen trunk with cut ends, moss and two pale mushrooms. Breaks.")

g = Clay("log_b", (0, 0, 0))  # a stump
a = np.arctan2(Z, X)
wide = 8.4 + 0.8 * np.sin(a * 7) + curve(Y, (0, 2.6), (3, 0.7), (6, 0)) * (0.6 + 0.4 * np.sin(a * 5 + 1))
rim = 13.5 + 1.6 * np.sin(a * 3 + 1) + 1.2 * (np.sin(a * 7) > 0.4)
g.add((R < wide) & (Y > 0) & (Y < rim), pick(0.5 + 0.5 * np.sin(a * 14) + 0.3 * noise(57, X, Y / 4, Z), "D", 0.36, "E", 0.95, "F"))
g.cut((R < 6.9) & (Y > 11.6))
g.paint((R < 6.9) & (Y > 10) & (Y < 12), pick(np.sin(R * 2.2 + 0.4 * np.sin(a * 2)), "E", -0.1, "F"))
g.paint((R < 0.9) & (Y > 10), "D")
g.paint(g.skin() & (R > 6.9) & (Y > 8) & (soft(58, 5) > 0.52), pick(noise(59), "A", 0.3, "B", 0.8, "C"))
g.add(tube([(-3, 11.5, -3), (-3.2, 14, -3.4)], (0.7, 0.7)), "B")
g.add(ball(-5.2, 14.6, -4, 2.2, 0.8, 1.4) | ball(-1.4, 15.4, -3, 2.2, 0.8, 1.4), "C")
for x, y, z in ((6.6, 5.5, 6.2), (8.4, 8.4, 2.6)):
    g.add(ball(x, y, z, 2.7, 0.9, 2.7), "G").paint(ball(x, y + 0.6, z, 2.7, 0.5, 2.7), "c")
g.cut(abs(X) > 12).cut(abs(Z) > 12)
single("log_b", g, "log b: a broken stump, rings on top, a sprout and shelf mushrooms. Breaks.")

# ---------------------------------------------------------------- clay pots, hollow
def pot(name, profile, seed, bands, note, mouth):
    g = Clay(name, (0, 0, 0))
    wide = curve(Y, *profile)
    top_ = profile[-1][0]
    g.add((R < wide) & (Y > 0) & (Y < top_), pick(0.7 * soft(seed, 5, True) + 0.3 * noise(seed, X, Y / 2, Z), "E", 0.40, "p"))
    g.cut((R < wide - 2.2) & (Y > 2))
    a = np.degrees(np.arctan2(X, Z)) + 360
    for lo, hi, rule in bands:
        m = (Y > lo) & (Y < hi) & (R > wide - 1.6)
        g.paint(m, rule(a, Y - lo, hi - lo))
    g.add((R < mouth) & (Y > top_ - 3) & (Y < top_ - 2), "D")
    single(name, g, note)

zig = lambda ink, ground, n: (lambda a, y, h: np.where(abs((a * n / 360) % 1 - 0.5) * 2 * h > y + 0.2, PAL.index[ink], PAL.index[ground]).astype(np.uint8))
flat = lambda ink: (lambda a, y, h: ink)
dots_ = lambda ink, ground, n: (lambda a, y, h: np.where(((a * n / 360) % 1 < 0.45) & (abs(y - h / 2) < h / 4 + 0.1), PAL.index[ink], PAL.index[ground]).astype(np.uint8))
pot("pot_a", ((0, 5.6), (2, 7.8), (6, 10.6), (10, 10.2), (12.5, 7.4), (13.5, 6.4), (14, 8), (16, 8)), 61,
    ((4, 5, flat("D")), (5, 9, zig("v", "E", 12)), (9, 10, flat("D")), (11, 12, flat("v")), (14, 16, flat("F"))),
    "pot a: a big-bellied clay jar with a painted zigzag. Breaks.", 5.6)
pot("pot_b", ((0, 6.4), (1.5, 6.4), (2, 5.6), (4, 7.6), (8, 9.4), (12, 8.8), (14, 6.4), (15, 6.4), (15.5, 7.8), (17, 7.8)), 62,
    ((5, 6, flat("v")), (7, 11, dots_("h", "g", 10)), (6, 7, flat("g")), (11, 12, flat("g")), (12, 13, flat("v")), (15.5, 17, flat("v"))),
    "pot b: a tall urn with a green band of dots. Breaks.", 5.4)

# ---------------------------------------------------------------- the big painted eggs
def egg(name, seed, base, base_dark, cap, crown_, rules, note):
    g = Clay(name, (0, 0, 0))
    # a nest of twigs
    a = np.arctan2(X, Z)
    nest = (np.hypot(R - 8.6, (Y - 2.4) * 1.1) < 2.9) & (Y > 0)
    g.add(nest, pick(np.sin(a * 9 + Y * 1.9 + R) + 0.7 * noise(seed), "D", 0.0, "E", 0.62, "F", 1.15, "G"))
    g.add((R < 7) & (Y > 0) & (Y < 2), "D")
    cy, up, down, wide = 12.2, 11.6, 11.0, 9.2
    t = np.where(Y > cy, (Y - cy) / up, (Y - cy) / down)
    shell = (R / wide) ** 2 + abs(t) ** curve(Y, (2, 2.2), (12, 2.0), (23, 1.75)) <= 1
    shell &= Y > 1
    g.add(shell, base)
    inside = (R / (wide - 2)) ** 2 + ((Y - cy) / (up - 2)) ** 2 <= 1
    deg = np.degrees(a) + 360
    for lo, hi, rule in rules:
        g.paint(shell & (Y > lo) & (Y < hi), rule(deg, Y - lo, hi - lo))
    petal = abs(np.cos(a * 4))
    g.paint(shell & (Y > 17.6), pick(R - 5.2 * petal, "y", 0.4, cap))
    g.paint(shell & (Y > 17.6) & (R < 4.6 * petal - 0.6), crown_)
    g.paint(shell & (R < 1.6) & (Y > 20), "y")
    g.paint(shell & (Y < 5), base_dark)
    g.add(inside, "X")          # what one sees when it bursts
    g.cut((R / (wide - 4)) ** 2 + ((Y - cy) / (up - 4)) ** 2 <= 1)
    single(name, g, note)

gem = lambda ink, ring, ground, n: (lambda a, y, h: np.select(
    [abs((a * n / 360) % 1 - 0.5) * 2.2 + abs(y - h / 2) / h * 2 < 0.55, abs((a * n / 360) % 1 - 0.5) * 2.2 + abs(y - h / 2) / h * 2 < 1.0],
    [PAL.index[ink], PAL.index[ring]], PAL.index[ground]).astype(np.uint8))
wave_ = lambda ink, ground, n: (lambda a, y, h: np.where(y < h / 2 + h * 0.34 * np.sin(np.radians(a) * n), PAL.index[ink], PAL.index[ground]).astype(np.uint8))
spots = lambda seed, ink, ground, share: (lambda a, y, h: np.where(noise(seed) > 1 - share, PAL.index[ink], PAL.index[ground]).astype(np.uint8))
egg("egg_a", 71, "w", "v", "t", "w", (
    (4, 7, zig("t", "w", 10)), (7, 8, flat("y")), (8, 14, gem("h", "y", "t", 7)), (14, 15, flat("y")),
    (15, 18, zig("w", "t", 10)), (18, 19, flat("y")), (19, 24, flat("t"))),
    "egg a: sunrise. Cream and coral with a gold belt of green stones. Always holds something. Breaks.")
egg("egg_b", 72, "h", "g", "h", "w", (
    (4, 7, wave_("g", "h", 8)), (7, 8, flat("y")), (8, 14, gem("w", "y", "g", 7)), (14, 15, flat("y")),
    (15, 19, wave_("h", "w", 8)), (19, 20, flat("y")), (20, 24, flat("h"))),
    "egg b: sea. Teal waves with a gold belt of pearls. Always holds something. Breaks.")
egg("egg_c", 73, "m", "n", "m", "I", (
    (4, 7, spots(74, "S", "m", 0.10)), (7, 8, flat("y")), (8, 14, gem("K", "y", "n", 7)), (14, 15, flat("y")),
    (15, 19, spots(75, "S", "m", 0.14)), (19, 20, flat("y")), (20, 24, flat("I"))),
    "egg c: night. Dark blue with stars and a gold belt of ice. Always holds something. Breaks.")

# ---------------------------------------------------------------- outside the border, only to look at: dark and quiet
for name, seed in (("wild_a", 91), ("wild_b", 92)):
    g = Clay(name, (0, 0, 0))
    v = 0.8 * soft(seed, 5) + 0.2 * noise(seed, X, Z * 0, Z)
    g.add(TILE & (Y > -2) & (Y < 0.2 + 1.2 * (v > 0.70)), pick(v, "4", 0.20, "U", 0.86, "A"))
    single(name, g, name.replace("_", " ") + ": ground outside the border.")

g = Clay("fern", (0, 0, 0))
for i in range(11):
    a = np.radians(i * 32.7)
    out, side_ = X * np.cos(a) + Z * np.sin(a), -X * np.sin(a) + Z * np.cos(a)
    far = 10.5 + 1.4 * np.sin(i * 2.2)
    high = curve(out / far, (0, 1), (0.35, 9 + (i % 3) * 2), (0.65, 9.5 + (i % 3) * 2), (1, 3.5))
    comb = (np.floor(out) % 2 == 0) | (abs(side_) < 0.8)
    g.add((out > 0) & (out < far) & (abs(side_) < 2.9 * (1 - out / far) + 0.6) & (abs(Y - high) < 0.9) & comb & (Y > 0),
          pick(np.where(abs(side_) < 0.8, 0.9, 0.30) + 0.25 * noise(93), "U", 0.72, "A"))
single("fern", g, "fern: stands outside the border.")

g = Clay("broadleaf", (0, 0, 0))
for i, (a, far, top_) in enumerate(((20, 9.5, 13), (95, 10.5, 9), (160, 9, 14), (235, 10.5, 10), (310, 10, 12))):
    a = np.radians(a)
    out, side_ = X * np.cos(a) + Z * np.sin(a), -X * np.sin(a) + Z * np.cos(a)
    high = curve(out / far, (0, 2), (0.3, top_), (0.7, top_ - 1), (1.1, top_ - 6))
    broad = 4.8 * np.sqrt(np.clip(1 - ((out / far - 0.62) / 0.44) ** 2, 0, 1))
    notch = (np.floor(out) % 4 == 0) & (abs(side_) > 2.2)
    g.add((abs(side_) < broad) & (abs(Y - high) < 1.0) & ~notch & (Y > 0), pick(np.where(abs(side_) < 0.8, 1.0, 0.2 + 0.3 * noise(94 + i)), "U", 0.40, "A", 0.95, "B"))
    g.under(tube([(0, 0, 0), (far * 0.3 * np.cos(a), top_, far * 0.3 * np.sin(a))], (0.9, 0.8)) & (Y > 0), "A")
single("broadleaf", g, "broadleaf: stands outside the border.")

g = Clay("tall_palm", (0, 0, 0))
for i in range(30):
    y = i + 0.5
    g.add(ball(0.004 * i * i, y, 0, 2.9 - 0.03 * i, 0.9, 2.9 - 0.03 * i), "D" if i % 4 else "E")
for i in range(9):
    a = np.radians(i * 40)
    out, side_ = (X - 3.4) * np.cos(a) + Z * np.sin(a), -(X - 3.4) * np.sin(a) + Z * np.cos(a)
    high = curve(out, (0, 31), (5, 36 + i % 2), (11, 33.6 + i % 2), (17, 24 + i % 3))
    broad = curve(out, (0, 0.8), (5, 2.2), (11, 3.0), (17, 0.7))
    g.add((out > 0) & (out < 17) & (abs(side_) < broad) & (abs(Y - high + 0.5 * abs(side_)) < 1.1), pick(np.where(abs(side_) < 0.75, 0.9, 0.35 + 0.25 * np.sin(out * 2.2)) - 0.1 * noise(95), "U", 0.40, "A"))
single("tall_palm", g, "tall palm: stands well outside the border.")

# ---------------------------------------------------------------- thorns that grow in from the edge
def spikes(name, seed, count, tall, fat, note):
    g = Clay(name, (0, 0, 0))
    rng = np.random.default_rng(seed)
    for i in range(count):
        ring = (i * 0.61803) % 1
        r, a = 9.0 * np.sqrt((i + 0.5) / count), i * 2.39996
        x, z = r * np.cos(a), r * np.sin(a)
        h = tall * (0.72 + 0.42 * rng.random()) * (1.12 - 0.35 * r / 9)
        lean = rng.normal(0, 0.16, 2) + np.array([x, z]) * 0.018
        mid = (x + lean[0] * h * 0.4 - 0.6, h * 0.5, z + lean[1] * h * 0.4)
        tip = (x + lean[0] * h, h, z + lean[1] * h)
        t = np.clip(Y / h, 0, 1)
        g.add(tube([(x, -0.5, z), mid, tip], (fat, fat * 0.72, 0.35)) & (Y > 0), pick(t + 0.12 * noise(seed + 1), "r", 0.34, "N", 0.80, "O"))
    g.cut(abs(X) > 12).cut(abs(Z) > 12)
    return g

# the warning fills the whole tile: dark clods pushed up, pink light in every crack, tips looking out
g = Clay("thorn_1", (0, 0, 0))
rng = np.random.default_rng(81)
mids = [(0.0, 0.0)] + [(8.0 * np.cos(a) + rng.uniform(-1.2, 1.2), 8.0 * np.sin(a) + rng.uniform(-1.2, 1.2)) for a in np.arange(7) * 0.8976 + 0.3]
mids += [(sx * 10.8, sz * 10.8) for sx in (-1, 1) for sz in (-1, 1)]
far = np.sort(np.array([np.hypot(X - x, Z - z) for x, z in mids]), 0)
own = np.argmin(np.array([np.hypot(X - x, Z - z) for x, z in mids]), 0)
split = far[1] - far[0]
inner = TILE & (np.maximum(abs(X), abs(Z)) < 11)
g.add(inner & (Y > 0) & (Y < 1), "O")
g.add(inner & (split > 1.5) & (Y > 0) & (Y < 1 + (own % 2)), pick(noise(83), "D", 0.55, "r"))
tips = spikes("tips", 85, 7, 4.6, 1.3, "")
g.g = np.where((tips.g > 0) & (g.g == 0), np.where(Y > 2.4, PAL.index["O"], PAL.index["N"]), g.g).astype(np.uint8)
single("thorn_1", g, "thorn 1, the warning: the whole tile cracks open and glows. Still safe to walk on.")
g = spikes("thorn_2", 82, 12, 11, 2.0, "")
g.under(TILE & (np.maximum(abs(X), abs(Z)) < 11) & (Y > 0) & (Y < 1), pick(soft(86, 4), "D", 0.55, "r"))
single("thorn_2", g, "thorn 2: half grown, for the few ticks in between.")
g = spikes("thorn_3", 82, 12, 20, 2.7, "")
g.under(TILE & (np.maximum(abs(X), abs(Z)) < 11.4) & (Y > 0) & (Y < 1.2), pick(soft(86, 4), "D", 0.55, "r"))
a = np.arctan2(X, Z)
for k in (0, 1):  # two runners wound round the foot
    y = 3.4 + 2.2 * k + 1.5 * np.sin(a * 2 + k * 2)
    g.add((abs(R - 9.6 + k * 1.4) < 1.0) & (abs(Y - y) < 1.0), pick(noise(84), "r", 0.45, "N"))
g.cut(abs(X) > 12).cut(abs(Z) > 12)
single("thorn_3", g, "thorn 3: full grown. The tile is closed for good.")
