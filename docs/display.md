# Display interface

The display reads the simulation and never changes it. Every module in `game/src/` that draws or sounds gets the same two things each frame and nothing else:

- [`Snapshot`](../game/src/view.rs), a resource with everything that exists at this moment.
- [`Happening`](../game/src/view.rs), a message for each thing that just took place. Each reader receives each one exactly once, regardless of frame rate, playback speed or a hitch.

Both are complete before any system of the `Present` set runs. New modules are registered in [lib.rs](../game/src/lib.rs).

## Modules

| File in `game/src` | What it does |
| --- | --- |
| session, input | Rounds, countdown, slow motion after the deciding hit, keys. Runs without a window |
| menu, settings | Pages and rows and what they do. Choices kept in `settings.toml` |
| view | Snapshot and Happening |
| theme | One map from `assets/themes`: models, light, music and what stands on the stage |
| voxel, clip | Read the text models and movements, build meshes, sample and blend poses |
| scene | Camera, sun, quality, and `Props`, which spawns and moves models |
| shade, cubes.wesl, finish.wesl | The one material of all cubes, the map of light on the field, the last pass over the picture |
| arena, items, bombs, flames, actors | What is on the board |
| effects | Loose cubes: dust, embers, smoke, splinters, leaves. `Cloud` takes requests from any module |
| words | Text cut into cubes: title, countdown, results |
| stage | The clearing behind the menu and the podium of the winner |
| interface, skin | Labels and pages, and the boards, digits and signs they are painted with |
| sound | Silent. Receives every Happening and every Cue |

Light of fires, glowing things and thorns does not use lights of the engine. A module calls `Glow::lamp` each frame, and `shade::paint` draws all lamps into a small texture that lies over the field. The same texture darkens the ground beside solid things and below things in the air. The cost does not depend on how many bombs go off.

[`Cue`](../game/src/session.rs) is a message for things to hear that are not part of a round: moving in a menu, changing, confirming, going back and the numbers of the countdown.

## Pictures without a window

`bomber-frames` runs the real game with its own clock and prepared keys and writes PNG files. `bomber-icons` takes the pictures of the interface from the models again. Both draw on the processor, or on the graphics card with `--gpu`. Run them from the root of the repository.

```powershell
cargo build --release --locked -p bomber-game --examples
target/release/examples/bomber-frames.exe title --size 1920x1080 --out dist/frames
target/release/examples/bomber-frames.exe chain --at 4.95 --frames 60 --rate 60 --out dist/frames
target/release/examples/bomber-frames.exe replay --file replays/1-1-0-3-150-0.json --every 30 --frames 40 --out dist/frames
target/release/examples/bomber-icons.exe
```

The scenes are listed in `scene` of [bomber-frames.rs](../game/examples/bomber-frames.rs).

Positions are in cells, x to the right and y down, with (0.5, 0.5) in the middle of the first cell. `Snapshot::ground` and `Snapshot::tile` turn them into world positions, with the middle of the field at the origin and one unit per cell. Durations are in seconds of round time. They stand still during a pause and follow the playback speed. After a round is decided the board freezes, but `now` and all ages keep running, so that a winner can celebrate.

## Snapshot

| Field | Meaning |
| --- | --- |
| round | Changes with every new board, also after a restart. Use it in the key of any entity |
| phase | Menu, Loading, Ready (countdown), Play, Break (round decided), Over (match decided). Menu also while the result of a match is shown |
| now | Round time |
| clock | Time since the board was put up, countdown included |
| waiting | Time until the start, before it |
| size, unit, tiles | Field size, subunits per cell, and every cell including the boundary with its kind |
| actors | One entry per seat, dead or alive |
| bombs, flames, items | What is on the board |
| burning | Boxes on fire with the time until they are gone |
| warnings | Cells about to grow thorns with the time until then |
| debug | Whether annotations are switched on |

**Actors** have seat, role, position, facing, walking speed and the distance covered on foot (`travel`, for matching steps to the ground). `pose` is the single most telling pose with its `age`: Stand, Walk, Push (against a pillar), Place, Kick, Throw, Win or Dead. Place, Kick and Throw take over for 10, 12 and 18 ticks. For blending, `stance` holds what the legs do below such an act, and `deed` the latest act with the time since.

**Bombs** have id, owner, `quick`, range, ground position, `left` (seconds until the blast, for a flying one at least until it lands), `total` and `triggered` (about to follow another blast). `flight` is one of:

- Rest.
- Slide with its direction.
- Air with direction, takeoff and landing cell, `progress` from 0 to 1 along the current hop and the duration of the hop. `height(peak)` gives an arc.

**Flames** have the id and owner of their charge, `quick`, cell, arm direction (Stay in the center), `reach` (cells from the center), `tip` (last cell of the arm), `age` and `left`. Flames of several charges can share a cell.

`Roster` in [scene.rs](../game/src/scene.rs) keeps one group of entities per object for as long as it exists. A model or animation attached to it stays with the same player, charge or box.

## Happenings

Each one has the round and the [event](../core/src/lib.rs). Every event has a tick, a kind, a cell (x, y) and an exact position (px, py) in subunits. The other fields are empty where they do not apply.

| Kind | Position | Fields |
| --- | --- | --- |
| start | Middle of the field | |
| place | Charge | seat, id, quick |
| throw | Charge at takeoff | seat, id, quick, dir, land (cell), ticks (flight time) |
| bounce | Cell of the bounce | seat (owner), id, quick, dir, land, ticks |
| land | Landing cell | seat (owner), id, quick, dir |
| kick | Charge | seat (who kicked), id, quick, dir |
| stop | Where a slide ended | seat (owner), id, quick, dir |
| explode | Charge | seat (owner), id, quick, arms (cells covered up, right, down, left) |
| break | Box | seat (owner of the fire), quick, egg |
| reveal | Pickup | item |
| pickup | Player | seat, item |
| burn | Pickup | seat (owner of the fire), quick, item |
| dud | Charge that vanished after a death | seat (owner), id, quick |
| death | Player | seat |
| warning | Cell | ticks until it grows |
| thorn | Cell | |
| end | Winner, or the middle after a draw | seat (winner) |

A thorn silently removes whatever was in its cell. A dud can be in the air, in which case its position is the start of the current hop.
