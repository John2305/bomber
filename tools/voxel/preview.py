"""Draws models, clips and a whole arena. See README.md in this folder.

    python preview.py model NAME [NAME ...] -o out.png
    python preview.py clip tide walk -o out.png
    python preview.py reel tide -o out.png     walking, turning, all clips in a row, 12 frames a second
    python preview.py scene [scene.txt] -o out.png
    python preview.py cast -o out.png          both characters: four sides, all clips
    python preview.py props -o out.png         every other model
"""
import argparse
import os
import random

import numpy as np
from PIL import Image, ImageDraw, ImageFont

from render import shoot
from voxels import ASSETS, HERE, Palette, assemble, lines_of, load_clips, load_model, merge, mix, place, rotation

PAL = Palette()
TILE = 24       # cubes along one tile
LEAN = 14       # degrees the characters lean away from the camera, in the world, so that faces can be seen
PITCH = 55
_models, _clips = {}, {}


def model(name):
    if name not in _models:
        _models[name] = load_model(name, PAL)
    return _models[name]


def clips(name):
    if name not in _clips:
        _clips[name] = load_clips(name)
    return _clips[name]


def thing(name, at=(0, 0, 0), turn=0, clip=None, tick=0, scale=1.0, lift=0.0):
    pose = clips("props")[clip].sample(tick) if clip else {}
    root = place(rotation(0, turn, 0) @ np.eye(3) * scale, (at[0], at[1] + lift, at[2]))
    return [(p.grid, m) for p, m in assemble(model(name), pose, root)]


def actor(name, clip, tick, at=(0, 0, 0), turn=0, lean=LEAN, base="idle"):
    c = clips(name)[clip]
    pose = c.sample(tick)
    if c.over:
        pose = merge(clips(name)[base].sample(tick), pose)
    root = place(rotation(-lean, 0, 0), at) @ place(rotation(0, turn, 0), (0, 0, 0))
    return [(p.grid, m) for p, m in assemble(model(name), pose, root)]


def bomb(name, at, scale=1.0, lift=0.0, turn=0, tick=12):
    out = thing(name, at, turn, "swell", tick, scale, lift)
    if name.startswith("bomb"):
        fuse = model(name).parts["fuse"]
        tip = np.argwhere(fuse.grid)[np.argwhere(fuse.grid)[:, 1].argmax()] + 0.5 - np.array(fuse.pivot) + np.array(fuse.joint)
        out += thing("spark", (at[0] + tip[0] * scale, at[1] + lift + tip[1] * scale + 1, at[2] + tip[2] * scale), 0, "spark", 3, 0.6 if name == "bomb_1" else 1)
    return out


def item(kind, at, tick=20):
    return thing("item_" + kind, at, 0, "item", tick) + thing("halo", at, 0, "halo", tick)


def broken(name, at, t, seed=1):
    """The chunks t ticks after the box burst."""
    rng, out, m = random.Random(seed), [], model("break_" + name)
    for p in m.parts.values():
        j = np.array(p.joint)
        way = np.array([j[0], 0, j[2]]) / max(np.hypot(j[0], j[2]), 1)
        v = way * rng.uniform(0.5, 1.1) + np.array([rng.uniform(-.2, .2), rng.uniform(1.0, 1.9), rng.uniform(-.2, .2)])
        pos = j + v * t - np.array([0, 0.075 * t * t, 0])
        pos[1] = max(pos[1], 1.5)
        spin = rotation(*(rng.uniform(-9, 9) * t for _ in range(3)))
        shrink = min(1.0, max(0.05, 1.25 - t / 34))
        out.append((p.grid, place(spin * shrink, np.add(at, pos)) @ place(np.eye(3), np.negative(p.pivot))))
    return out


def ground(w, h, x0=0, y0=0, seed=3):
    out, rng = [], random.Random(seed)
    for y in range(h):
        for x in range(w):
            kind = ("grass" if (x + y + x0 + y0) % 2 == 0 else "soil") + rng.choice("_a _b".split())
            out += thing("ground_" + kind, centre(x, y), rng.choice((0, 90, 180, 270)))
    return out


def centre(x, y):
    return ((x + 0.5) * TILE, 0, (y + 0.5) * TILE)


FACING = {"down": 0, "right": 90, "up": 180, "left": -90}


def scene(path):
    rows, out, rng, taken = [], [], random.Random(7), []
    mode = None
    extra = []
    for _, line in lines_of(path):
        word = line.split("#")[0].split() if mode != "board" or len(rows) == 11 else [line.strip()]
        if word == ["board"]:
            mode = "board"
        elif mode == "board" and len(rows) < 11:
            rows.append(word[0])
        elif word:
            extra.append(word)
    h, w = len(rows), len(rows[0])
    out += ground(w, h)
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            at = centre(x, y)
            if c == "#":
                out += thing("pillar_" + "abc"[(x // 2 * 2 + y // 2) % 3], at, 0)
            elif c == "t":
                out += thing("tree_" + rng.choice("aabcc"), at, rng.choice((0, 90, 180, 270)))
            elif c == "l":
                out += thing("log_" + rng.choice("ab"), at, rng.choice((0, 0, 180)))
            elif c == "p":
                out += thing("pot_" + rng.choice("ab"), at, rng.choice((0, 90, 180, 270)))
            elif c in "abc":
                out += thing({"a": "egg_k", "b": "egg_h", "c": "egg_m"}[c], at)
    # the border and the jungle outside
    for x in range(-1, w + 1):
        for y in (-1, h):
            if -1 < x < w:
                out += thing("hedge_" + rng.choice("aabc"), centre(x, y), rng.choice((0, 180)))
    for y in range(h):
        for x in (-1, w):
            out += thing("hedge_" + rng.choice("aabc"), centre(x, y), rng.choice((90, -90)))
    for x, y, t in ((-1, -1, 0), (w, -1, 90), (-1, h, 270), (w, h, 180)):
        out += thing("border_rock", centre(x, y), t)
    for y in range(-4, h + 4):
        for x in range(-6, w + 6):
            if -2 < x < w + 1 and -2 < y < h + 1:
                continue
            out += thing(rng.choice(("wild_a", "wild_b")), centre(x, y), rng.choice((0, 90, 180, 270)))
            out += thing("ground_soil_a", np.add(centre(x, y), (0, -1, 0)))
            near = x in (-2, w + 1) or y in (-2, h + 1)
            pickings = ("fern", None, None, "broadleaf") if near else ("tall_palm", "fern", "broadleaf", "tall_palm", None)
            kind = rng.choice(pickings)
            if kind == "tall_palm" and y > h - 3:
                kind = "fern"
            if kind:
                cx, _, cz = centre(x, y)
                out += thing(kind, (cx + rng.uniform(-5, 5), 0, cz + rng.uniform(-5, 5)), rng.uniform(0, 360))
    for word in extra:
        kind, a = word[0], word[1:]
        if kind == "actor":
            out += actor(a[0], a[4], float(a[5]), centre(float(a[1]), float(a[2])), FACING[a[3]], base="walk")
        elif kind == "bomb":
            out += bomb(a[0], centre(float(a[1]), float(a[2])), float(a[4]) if len(a) > 4 else 1, float(a[3]) * TILE if len(a) > 3 else 0)
        elif kind == "item":
            out += item(a[0], centre(float(a[1]), float(a[2])), rng.uniform(0, 120))
        elif kind == "blast":
            out += blast(a[0], int(a[1]), int(a[2]), [int(v) for v in a[3:7]])
        elif kind == "break":
            out += broken(a[0], centre(float(a[1]), float(a[2])), float(a[3]))
        elif kind == "thorn":
            out += thing("thorn_" + a[0], centre(float(a[1]), float(a[2])), 90 * rng.randrange(4) if a[0] != "1" else 0, "thorn_warn" if a[0] == "1" else None, 7)
        elif kind == "burn":
            out += thing(a[0], centre(float(a[1]), float(a[2])), 0, "burn", 3)
            for i in range(5):
                an = i * 1.2566
                out += thing(("flame_m", "flame_l")[i % 2], np.add(centre(float(a[1]), float(a[2])), (8.5 * np.sin(an), 6 * (i % 2), 8.5 * np.cos(an))))
    return out, w, h


def blast(kind, x, y, reach):
    tag = lambda i: "ab"[i % 2]
    out = thing("%s_core_%s" % (kind, tag(x)), centre(x, y), 0, "blaze", 5)
    for (dx, dy, turn), far in zip(((-1, 0, 180), (1, 0, 0), (0, -1, 90), (0, 1, -90)), reach):
        for i in range(1, abs(far) + 1):  # a negative reach is a blast stopped by something, so it has no thin end
            out += thing("%s_%s_%s" % (kind, "end" if i == far else "arm", tag(i)), centre(x + dx * i, y + dy * i), turn, "blaze", 5)
    reach = [abs(v) for v in reach]
    rng = random.Random(x * 31 + y)
    for _ in range(8 + 5 * sum(map(abs, reach))):
        horizontal = rng.random() < 0.5
        u = rng.uniform(-reach[0] - .4, reach[1] + .4) if horizontal else rng.uniform(-.4, .4)
        v = rng.uniform(-.4, .4) if horizontal else rng.uniform(-reach[2] - .4, reach[3] + .4)
        cx, _, cz = centre(x + u, y + v)
        out += thing("ember" if kind == "fire" else "spore", (cx, rng.uniform(14, 30), cz), rng.uniform(0, 90), scale=rng.uniform(0.5, 1.1))
    return out


def picture_scene(path, width=1920, height=1080, spp=25, scale=3.75):
    parts, w, h = scene(path)
    return shoot(parts, PAL, width, height, scale * width / 1920, (w * TILE / 2, 6, h * TILE / 2 + 2), PITCH, 0, spp, (20, 30, 22), bloom=0.4)


# ---------------------------------------------------------------- sheets

class Sheet:
    def __init__(self, width, height, labels, back=(46, 56, 46)):
        self.im = Image.new("RGB", (width, height), back)
        self.pen, self.labels = ImageDraw.Draw(self.im), labels
        self.back = back

    def text(self, x, y, key, size=22, colour=(226, 224, 208), middle=False):
        text = self.labels.get(key, key.replace("_", " "))
        for name in ("msyh.ttc", "DejaVuSans.ttf"):
            try:
                font = ImageFont.truetype(name, size)
                break
            except OSError:
                font = ImageFont.load_default()
        if middle:
            x -= self.pen.textlength(text, font=font) / 2
        self.pen.text((x, y), text, fill=colour, font=font)

    def shot(self, x, y, w, h, parts, scale, mid, pitch=PITCH, yaw=0, spp=16, floor="2", back=None):
        if floor:
            parts = parts + [(np.full((120, 1, 120), PAL.index[floor], np.uint8), place(np.eye(3), (-60, -1, -60)))]
        self.im.paste(shoot(parts, PAL, w, h, scale, mid, pitch, yaw, spp, back or self.back), (x, y))


ACTS = {"place": (0, 3, 6, 10), "kick": (1, 3, 6, 12), "throw": (0, 3, 6, 13), "push": (0, 9, 18, 27)}
MOMENTS = {"tide": {"win": (4, 9, 40, 70), "die": (0, 9, 20, 58), "spawn": (20, 34, 39, 61)},
           "star": {"win": (0, 30, 60, 90), "die": (2, 14, 30, 44), "spawn": (16, 30, 42, 66)}}


def sheet_cast(labels, spp=16):
    tall = 1500
    s = Sheet(2400, 2 * tall, labels)
    for half, who in enumerate(("tide", "star")):
        top = half * tall
        s.text(24, top + 14, who, 34)
        for i, (key, turn) in enumerate((("front", 0), ("left_side", -90), ("back", 180), ("right_side", 90))):
            s.shot(20 + i * 390, top + 64, 380, 500, actor(who, "idle", 0, turn=turn, lean=0), 10.6, (0, 21, 0), pitch=10, spp=spp, floor=None)
            s.text(210 + i * 390, top + 566, key, 20, middle=True)
        for i, turn in enumerate((0, 90, 180, -90)):
            s.shot(1590 + (i % 2) * 395, top + 64 + (i // 2) * 252, 385, 245, actor(who, "idle", 0, turn=turn), 5.4, (0, 16, 0), spp=spp)
        s.text(1985, top + 568, "game_view", 20, middle=True)
        for i in range(6):
            s.shot(20 + i * 197, top + 610, 190, 230, actor(who, "walk", i * 4), 5.0, (0, 17, 0), spp=spp)
            s.shot(20 + i * 197, top + 845, 190, 200, actor(who, "walk", i * 4, turn=90, lean=0), 4.3, (0, 20, 0), pitch=12, spp=spp)
        s.text(610, top + 1050, "walk", 20, middle=True)
        for k, clip in enumerate(("place", "kick", "throw", "push")):
            x0 = 1210 + (k % 2) * 590
            y0 = top + 610 + (k // 2) * 240
            for i, t in enumerate(ACTS[clip]):
                s.shot(x0 + i * 144, y0, 140, 205, actor(who, clip, t, turn=35 if clip != "push" else 60), 3.7, (0, 17, 0), spp=spp)
            s.text(x0 + 288, y0 + 206, clip, 20, middle=True)
        for k, clip in enumerate(("win", "die", "spawn")):
            x0 = 20 + k * 793
            for i, t in enumerate(MOMENTS[who][clip]):
                s.shot(x0 + i * 193, top + 1100, 189, 320, actor(who, clip, t), 4.2, (0, 21, 0), spp=spp)
            s.text(x0 + 386, top + 1426, clip, 20, middle=True)
    return s.im


# ---------------------------------------------------------------- moving pictures, laid out frame by frame

STORY = (  # clip laid over which base, facing, moving, ticks
    ("walk", "right", 1, 30), ("walk", "down", 1, 30), ("walk", "left", 1, 30), ("walk", "up", 1, 30),
    ("walk", "down", 1, 10), ("place", "down", 1, 14), ("walk", "down", 1, 16), ("kick", "down", 1, 18), ("walk", "down", 1, 12),
    ("idle", "right", 0, 12), ("push", "right", 0, 36), ("throw", "right", 0, 24), ("idle", "down", 0, 24),
    ("win", "down", 0, 120), ("die", "down", 0, 60), ("spawn", "down", 0, 90))


SOFT = ("hair", "skirt", "bow", "cape", "tail_l", "tail_r")  # come round a little later than the body


def reel(who, story=STORY, every=5, speed=1.6):
    """Plays the story tick by tick the way the game would: walking goes by distance, 4 ticks between two clips,
    6 ticks for a turn. Hands back (parts, where, clip) for every `every`-th tick."""
    book, out = clips(who), []
    at, turn, walked, clock = np.zeros(3), float(FACING[story[0][1]]), 0.0, 0
    old, shown, since, last = None, None, 99, None
    start, turned, late = turn, 99, turn
    for name, way, moving, ticks in story:
        clip = book[name]
        if name != last:
            old, since, last = shown, 0, name
        for t in range(ticks):
            if t == 0:
                start, turned = turn, 0
            goal = FACING[way]
            u = min(1.0, (turned + 1) / 6)
            turned += 1
            turn = start + ((goal - start + 180) % 360 - 180) * u * u * (3 - 2 * u)
            late += ((turn - late + 180) % 360 - 180) * 0.25
            drag = float(np.clip((late - turn + 180) % 360 - 180, -28, 28))
            if moving:
                at = at + speed * np.array([np.sin(np.radians(goal)), 0, np.cos(np.radians(goal))])
                walked += speed
            stride = float(book["walk"].notes["stride"][0][0])
            walk = book["walk"].sample(walked / stride * book["walk"].length)
            pose = walk if name == "walk" else clip.sample(t)
            if clip.over:
                pose = merge(walk if moving else book["idle"].sample(t), pose)
            if old is not None and since < 4 and name not in ("die", "spawn"):
                pose = mix(old, pose, (since + 1) / 5, [p.name for p in model(who).parts.values() if p.hidden])
            shown, since = pose, since + 1
            pose = dict(pose)
            for soft in SOFT:
                if soft in pose:
                    x, y, z = pose[soft].get("rot", (0, 0, 0))
                    pose[soft] = dict(pose[soft], rot=(x, y + drag, z))
            if clock % every == 0:
                root = place(rotation(-LEAN, 0, 0), at) @ place(rotation(0, turn, 0), (0, 0, 0))
                out.append(([(p.grid, m) for p, m in assemble(model(who), pose, root)], at.copy(), name))
            clock += 1
    return out


def sheet_reel(who, labels, spp=9, wide=12):
    frames = reel(who)
    w, h, scale = 160, 176, 3.3
    s = Sheet(wide * w, -(-len(frames) // wide) * h, labels)
    floor = ground(9, 9)
    for i, (parts, at, name) in enumerate(frames):
        base = np.floor(at / TILE / 2) * TILE * 2 - np.array([4, 0, 4]) * TILE
        move = place(np.eye(3), base)
        x, y = i % wide * w, i // wide * h
        s.shot(x, y, w - 2, h - 2, parts + [(g, move @ m) for g, m in floor], scale, at + np.array([0, 15, 0]), spp=spp, floor=None)
        s.text(x + 5, y + 2, "%d %s" % (i, name), 13)
    return s.im


PROPS = (
    ("row_ground", ["ground_grass_a", "ground_grass_b", "ground_soil_a", "ground_soil_b", "hedge_a", "hedge_b", "hedge_c", "border_rock", "pillar_a", "pillar_b", "pillar_c"]),
    ("row_boxes", ["tree_a", "tree_b", "tree_c", "log_a", "log_b", "pot_a", "pot_b", "egg_k", "egg_h", "egg_m"]),
    ("row_breaks", ["break:tree_a", "break:tree_b", "break:tree_c", "break:log_a", "break:log_b", "break:pot_a", "break:pot_b", "break:egg_k", "break:egg_h", "break:egg_m"]),
    ("row_bombs", ["bomb:bomb_1", "bomb:bomb_2", "bomb:bomb_3", "bomb:pod_1", "bomb:pod_2", "item:bomb", "item:fire", "item:speed", "thorn_1", "thorn_2", "thorn_3"]),
    ("row_fire", ["fire_core_a", "fire_arm_a", "fire_end_a", "flame_l", "flame_m", "flame_s", "pollen_core_a", "pollen_arm_a", "pollen_end_a", "puff_l", "puff_m"]),
    ("row_wild", ["fern", "broadleaf", "tall_palm", "wild_a"]),
)


def sheet_props(labels, spp=16):
    cell, high = 214, 300
    s = Sheet(11 * cell + 30, len(PROPS) * (high + 46) + 20, labels)
    for r, (key, names) in enumerate(PROPS):
        y = 12 + r * (high + 46)
        s.text(18, y, key, 22)
        for i, name in enumerate(names):
            kind, _, rest = name.rpartition(":")
            if kind == "break":
                parts = broken(rest, (0, 0, 0), 11)
            elif kind == "bomb":
                parts = bomb(rest, (0, 0, 0))
            elif kind == "item":
                parts = item(rest, (0, 0, 0), 0)
            else:
                parts = thing(rest, (0, 2, 0) if rest.startswith("ground") else (0, 0, 0))
            big = 4.0 if rest == "tall_palm" else 5.6 if kind == "break" else 7
            s.shot(18 + i * cell, y + 34, cell - 6, high, parts, big, (0, 24 if rest == "tall_palm" else 10, 0), pitch=42, yaw=18 if not kind and not rest.startswith(("fire", "pollen")) else 0, spp=spp)
    return s.im


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("what", choices=("model", "clip", "reel", "scene", "cast", "props"))
    p.add_argument("names", nargs="*")
    p.add_argument("-o", "--out", default="preview.png")
    p.add_argument("--labels", help="text file with lines `key = words` for the sheets")
    p.add_argument("--spp", type=int, default=16, help="samples per pixel, a square number")
    p.add_argument("--size", type=int, default=1920, help="width of the arena picture")
    a = p.parse_args()
    labels = {}
    if a.labels:
        with open(a.labels, encoding="utf-8") as f:
            labels = dict((v.strip() for v in line.split("=", 1)) for line in f if "=" in line)
    if a.what == "scene":
        im = picture_scene(a.names[0] if a.names else os.path.join(HERE, "scene.txt"), a.size, a.size * 9 // 16, a.spp)
    elif a.what == "cast":
        im = sheet_cast(labels, a.spp)
    elif a.what == "props":
        im = sheet_props(labels, a.spp)
    elif a.what == "reel":
        im = sheet_reel(a.names[0], labels, a.spp)
    elif a.what == "clip":
        who, name = a.names[:2]
        c = clips(who)[name]
        n = 8
        s = Sheet(n * 210, 520, labels)
        for i in range(n):
            t = c.length * i / (n if c.loop else n - 1)
            s.shot(i * 210, 0, 206, 256, actor(who, name, t), 5.4, (0, 15, 0), spp=a.spp)
            s.shot(i * 210, 260, 206, 256, actor(who, name, t, turn=90, lean=0), 5.4, (0, 19, 0), pitch=12, spp=a.spp)
        im = s.im
    else:
        s = Sheet(len(a.names) * 300, 640, labels)
        for i, name in enumerate(a.names):
            s.shot(i * 300, 0, 296, 316, thing(name), 7.5, (0, 14, 0), spp=a.spp)
            s.shot(i * 300, 320, 296, 316, thing(name), 7.5, (0, 16, 0), pitch=15, yaw=30, spp=a.spp)
        im = s.im
    im.save(a.out)
    print(a.out, im.size)


if __name__ == "__main__":
    main()
