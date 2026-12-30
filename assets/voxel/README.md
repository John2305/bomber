# Voxel models

Everything on the field is built from small cubes and stored as text: open a file in any editor, change a letter, save.
The text files are the source. (`tools/voxel/sculpt` holds the scripts that made the first version of each; running one
again overwrites the file.)

- `palette.txt`: the only colours there are.
- `*.txt`: one model each.
- `anim/tide.txt`, `anim/star.txt`: how the two characters move. `anim/props.txt`: how things move.

## Size and directions

- **One tile is 24 cubes.** Characters are about 35 cubes high, pillars 14, boxes about 18, the big eggs 24.
- x runs to the right, y up, z towards the viewer (down on the map). Right-handed, the same as Bevy.
- Every model looks towards +z, which is "down" on the map. Turn about y: down 0, right 90, up 180, left -90 degrees.
- (0, 0, 0) of a model is the middle of its tile on the ground.

## Palette

```
# char  name  colour  [glow]
Y flame_orange  #FF7F1A 1.0
```

`.` is always empty. Colours are sRGB. `glow` is light the cube gives off by itself, as a multiple of its own colour;
0 when left out.

## Models

```
model tide
                        several parts, each one rigid piece:
part head
parent body             moves with this part; left out = moves with the whole model
hidden                  only drawn while the running clip gives it a `scale`
joint 0 5 0             where its pivot sits, counted from the parent's pivot (from (0, 0, 0) without a parent)
pivot 9 0 10            the same point inside the part's own grid, counted from its lowest corner
size 23 18 19           x y z
layer 0                 one floor of the part, the lowest is 0; `layer 4-7` = four equal floors; empty floors are left out
.......................
...bbabb...             `size z` rows of `size x` characters, seen from above:
...                     left to right is x, the first row is the farthest back (lowest z)
```

Lines that begin with `#` are comments. (The remarks to the right above are not part of the format.)

## Clips

```
clip walk
length 24               ticks, 60 a second
loop                    otherwise it stops at the last key
stride 38               only for walking: cubes covered in one loop
over                    laid over another clip: replaces only the parts it names
key 6 out
  body  pos 0 1.6 0   rot 7 0 5   scale 1.05 0.97 1.05
```

- `rot` is in degrees, `pos` in cubes and added to the joint, `scale` takes one number or three. Not mentioned = 0, 0, 1.
- Order for one part: scale, then roll about z, then pitch about x, then turn about y, then move to the joint.
  In Bevy: `Quat::from_euler(EulerRot::YXZ, y, x, z)`.
- `root` is not a part: it moves the whole model about (0, 0, 0).
- Every part and channel has its own track. Between two keys that mention it the value runs from one to the other;
  the word after the tick of the **later** key says how: `smooth` (default, 3t^2 - 2t^3), `linear`, `in` (t^2),
  `out` (1 - (1 - t)^2), `step` (stays, then jumps).
- In a loop, the last key runs on into key 0. A key exactly at `length` is for whole turns: the value reaches it and
  then starts again from key 0.

World matrix of a part = model place and turn x root x (joint + pos, rot, scale) of each parent down to the part x move by -pivot.

### Characters

| Clip | When | |
| --- | --- | --- |
| `idle` | standing | loop, blinks |
| `walk` | moving | loop; advance it by distance / `stride`, not by time |
| `place` | bomb laid at the feet | over idle or walk, 14 ticks |
| `kick` | bomb kicked | over idle or walk, 18 ticks |
| `push` | pressed against a pillar, ready to throw | loop |
| `throw` | bomb thrown; it leaves the hands at tick 0 | 24 ticks |
| `win`, `die`, `spawn` | end and start of a round | loop, 60, 84 ticks |

- Blend about 4 ticks from one clip to the next, `die` and `spawn` without blending. Hidden parts are never blended.
- In `walk` the standing foot slides back exactly as fast as the character moves on, so it stays put on the ground.
  That only holds while the clip is driven by distance and `stride` is left as it is.
- Turn to a new direction in 6 ticks, eased, the shorter way round. Let `hair`, `skirt`, `bow`, `cape`, `tail_l` and
  `tail_r` come round later: follow = follow + (turn - follow) x 0.25 each tick, and add follow - turn, at most
  28 degrees, to their y rotation. `reel` in `tools/voxel/preview.py` shows it.
- **Lean both characters 14 degrees away from the camera** (turn about the world's x axis at their feet, -14 degrees,
  after the turn for the direction they face). Seen from 55 degrees above, this is what makes the faces readable.
- Parts named `glad` and `dizzy` are eyelids laid over the eyes. `star`'s black hole and its ring have no parent: they
  float beside her by themselves.

### Things

Which of these a map uses stands in its file in `assets/themes`.

| Model | Clip | |
| --- | --- | --- |
| `ground_grass_a/b`, `ground_soil_a/b` | | grass where x + y is even, soil where it is odd; any quarter turn |
| `hedge_a/b/c`, `border_rock` | | border; the rock stands in the four corners |
| `pillar_a/b/c` | | never break |
| `tree_a/b/c`, `log_a/b`, `pot_a/b` | `burn` while on fire | ordinary boxes, choose by tile |
| `egg_d` through `egg_m` | `egg`, `burn` | ten painted jungle shells, always hold something |
| `break_*` | | the same box in 9 to 15 chunks, for the moment after `burn`; at rest they stand together as the whole box, so the swap does not show. Throw every chunk outwards from the middle, up, spinning, and shrink it away within 35 ticks |
| `bomb_1/2/3` | `swell` at speed 1, 1.6, 3 | first, second and last third of the fuse; `drop` when it lands or stops, `roll` when kicked |
| `pod_1/2` | same | the quick bomb that hurts nobody; change to 2 half-way |
| `spark` | `spark` | on the highest cube of the bomb's part `fuse`; scale 0.6 on `bomb_1` |
| `item_bomb/fire/speed` | `item_appear`, then `item` | they face forward in the file; the clip tips them back towards the camera and keeps the coconut (`nut`) upright |
| `halo` | `halo` | gold ring on the ground under every item |
| `fire_core/arm/end_a/b` | `blaze` | the blast. `arm` lies along x, `end` thins out towards +x; turn them for the other directions. A blast stopped by a box or a pillar ends with an `arm`. Swap a and b every 3 ticks |
| `pollen_*` | `blaze` | the same for the quick bomb |
| `flame_s/m/l`, `ember`, `puff_s/m/l`, `spore` | | single tongues, puffs and grains to scatter |
| `thorn_1/2/3` | `thorn_warn`, `thorn_grow` | 1 fills the tile with glowing cracks as the warning, 2 for 4 ticks of growing, 3 closes it for good |
| `landing` | | under a thrown bomb, on the tile where it comes down |
| `dust_*`, `smoke_*`, `mote_*`, `leaf_*`, `petal`, `wave` | | loose cubes of `effects` |
| `wild_a/b`, `fern`, `broadleaf`, `tall_palm` | | outside the border, only to look at |

Brightness is part of the design: ground dull and dark, boxes in the middle, characters, bombs and items bright, fire
brightest. Bright red belongs to the chili and to bombs about to go off, nothing else. Keep it when changing colours.
