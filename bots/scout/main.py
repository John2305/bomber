"""A small protocol 1 player. Find a way out before lighting a long fuse."""
import json
import sys
from collections import deque

STEPS = {"up": (0, -1), "right": (1, 0), "down": (0, 1), "left": (-1, 0)}


def xy(obj):
    return obj["x"], obj["y"]


def decide(state, rules):
    grid = state["grid"]
    unit = rules["unit"]

    def cell(player):
        return player["px"] // unit, player["py"] // unit

    def tile(p):
        x, y = p
        return grid[y][x] if 0 <= y < len(grid) and 0 <= x < len(grid[y]) else "#"

    def cross(p, reach):
        # Approximate a blast without simulating screens or kicks.
        yield p
        for dx, dy in STEPS.values():
            x, y = p
            for _ in range(reach):
                x, y = x + dx, y + dy
                t = tile((x, y))
                if t in "#^~":
                    break
                yield x, y
                if t != ".":
                    break

    players = {p["seat"]: p for p in state["players"]}
    me = players[state["you"]]
    if not me["alive"]:
        return "stay", False
    # A duel has exactly two seats, numbered 0 and 1.
    here, rival = cell(me), cell(players[1 - state["you"]])
    # A queued press lands after several ticks. Hold its escape direction.
    for order in state["pending"]:
        if order["bomb"]:
            return order["move"], False

    occupied = {xy(b) for b in state["bombs"]}
    sparks = {xy(f) for f in state["flames"]}
    blocked = {xy(f) for f in state["flames"] if not f["quick"]}
    blocked.update(xy(t) for t in state["thorns"])
    danger = set(blocked)
    for b in state["bombs"]:
        cells = cross(xy(b["land"] or b), b["fire"])
        # Even harmless pod fire can ignite a real bomb.
        (sparks if b["quick"] else danger).update(cells)

    def routes():
        # Each reachable cell gets one shortest route and its first key.
        queue = deque([(here, "stay", 0)])
        seen = {here}
        while queue:
            p, first, distance = queue.popleft()
            yield p, first, distance
            for key, (dx, dy) in STEPS.items():
                q = p[0] + dx, p[1] + dy
                if q in seen or q in occupied or q in blocked or tile(q) != ".":
                    continue
                if p not in danger and q in danger:
                    continue
                seen.add(q)
                queue.append((q, first if distance else key, distance + 1))

    if here in danger:
        return next(((k, False) for p, k, _ in routes() if p not in danger), ("stay", False))

    prizes = {xy(i) for i in state["items"]}
    blast = set(cross(here, me["fire"]))
    useful = rival in blast or any(tile(p) in "+E" for p in blast)
    ready = me["bombs_free"] and here not in occupied
    if ready and useful and here not in sparks:
        # Stop before planting so the queued moves cannot change the origin.
        if any(a["move"] != "stay" for a in state["pending"]):
            return "stay", False
        if me["quick_left"]:
            return "stay", True
        # Leave 20 ticks for steering and for the delayed change of direction.
        budget = me["speed"] * (rules["fuse"] - 20)
        for p, key, steps in routes():
            if p not in blast and steps * unit < budget:
                return key, True
        ready = False

    def score(route):
        p, _, distance = route
        nearby = abs(p[0] - rival[0]) + abs(p[1] - rival[1])
        value = 15 if p in prizes else 0
        if ready and distance <= 3:
            targets = set(cross(p, me["fire"]))
            value += 12 if rival in targets else 4 * any(tile(t) in "+E" for t in targets)
        return value - distance - 1.5 * nearby

    return max(routes(), key=score)[1], False


def main():
    for line in sys.stdin:
        msg = json.loads(line)
        if msg["type"] == "hello":
            rules = msg["rules"]
            reply = dict(type="ready", name="Scout", version="1.0")
        elif msg["type"] == "state":
            move, bomb = decide(msg, rules)
            reply = dict(type="act", tick=msg["tick"], move=move, bomb=bomb)
        elif msg["type"] == "match_end":
            break
        else:
            continue
        print(json.dumps(reply), flush=True)


if __name__ == "__main__":
    main()
