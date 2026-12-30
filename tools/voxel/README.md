# Voxel tools

Pictures of the models without starting the game. Python 3.10 or newer with numpy, scipy, numba and Pillow; runs on the
processor with at most four threads.

```
python preview.py model pillar_a egg_h -o out.png     game camera above, eye level below
python preview.py clip star walk -o out.png           eight moments of a clip
python preview.py reel tide -o out.png               walking, turning and every clip in a row, 12 frames a second
python preview.py cast -o cast.png                    both characters, every clip
python preview.py props -o props.png                  everything else
python preview.py scene scene.txt -o arena.png        a whole arena, laid out in scene.txt
```

`--spp 36` for a clean picture, `--spp 4` for a quick one. `--labels file` replaces the captions (`walk = ...`).
Set `NUMBA_CACHE_DIR` to keep the compiled code out of this folder.

- `voxels.py`: reads and writes the formats of `assets/voxel`, samples clips, works out the matrices. The short
  reference for a reader in another language.
- `render.py`: the ray tracer. Parallel camera, 55 degrees above the ground. Sun from the upper left and a little from
  the front, direction towards it (-0.52, 0.66, 0.54), colour (1.16, 1.02, 0.80); sky (0.36, 0.43, 0.56) from above fading to
  (0.20, 0.19, 0.15) from below; one bounce. Each cube is up to 3 % lighter or darker than its neighbour, so that
  flat areas still look built from cubes.
- `sculpt/`: scripts that shaped the first version of every model. `python sculpt/tide.py` writes `tide.txt` again and
  throws away changes made by hand. Run `shatter.py` after changing a box, it cuts the `break_` models from it.
  For one painted egg, run `python sculpt/shatter.py egg_h` to cut just its shell.
