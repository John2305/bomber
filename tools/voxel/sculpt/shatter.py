"""Break box models into chunks. Pass model names to rebuild just those boxes."""
import sys

from clay import *

BREAKS = {"tree_a": 12, "tree_b": 11, "tree_c": 12, "log_a": 11, "log_b": 11, "pot_a": 13, "pot_b": 13}
BREAKS.update({"egg_" + letter: 15 for letter in "defghijklm"})

for name in sys.argv[1:] or BREAKS:
    count = BREAKS[name]
    whole = load_model(name, PAL).parts["main"]
    cubes = np.argwhere(whole.grid)
    at = cubes + 0.5 - np.array(whole.pivot)
    stretch = np.array([0.45, 1.0, 1.0]) if name == "log_a" else np.array([1.0, 0.6, 1.0]) if name == "log_b" else np.ones(3)
    p = at * stretch
    rng = np.random.default_rng(len(name) * 31 + ord(name[-1]))
    seeds = [p[rng.integers(len(p))]]
    for _ in range(count - 1):  # each new middle as far as possible from the others
        gap = np.min([((p - s) ** 2).sum(1) for s in seeds], 0)
        seeds.append(p[np.argmax(gap * rng.uniform(0.6, 1.0, len(p)))])
    seeds = np.array(seeds)
    for _ in range(3):
        owner = np.argmin([((p - s) ** 2).sum(1) for s in seeds], 0)
        seeds = np.array([p[owner == k].mean(0) if (owner == k).any() else seeds[k] for k in range(count)])
    rough = rng.normal(0, 1.1, (count, 1)) + rng.random((count, len(p))) * 6
    owner = np.argmin(np.array([((p - s) ** 2).sum(1) for s in seeds]) + rough, 0)
    model = Model("break_" + name, note="Chunks of %s. At rest they stand together as the whole model; `joint` is the middle of each chunk." % name)
    for k in range(count):
        mine = cubes[owner == k]
        if len(mine) < 6:
            continue
        lo, hi = mine.min(0), mine.max(0) + 1
        grid = np.zeros(hi - lo, np.uint8)
        grid[tuple((mine - lo).T)] = whole.grid[tuple(mine.T)]
        middle = np.round(mine.mean(0) + 0.5)
        model.parts["c%d" % (k + 1)] = Part("c%d" % (k + 1), grid, middle - lo, None, middle - np.array(whole.pivot))
    write(model)
