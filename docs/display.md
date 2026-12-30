# Display interface

The display reads the simulation without changing it. Two inputs describe the field each frame. The interface, sound and some scenery also read `Session` for settings, match state and menu actions.

- [`Snapshot`](../game/src/view.rs), a resource with everything that exists at this moment.
- [`Happening`](../game/src/view.rs), a message for each thing that just took place. Each reader receives each one exactly once, regardless of frame rate, playback speed or a hitch.

Both are complete before any system of the `Present` set runs. New modules are registered in [lib.rs](../game/src/lib.rs).

## Modules

| File in `game/src` | What it does |
| --- | --- |
| session, input | Rounds, countdown, slow motion after the deciding hit, keyboard and controllers. Runs without a window |
| session/league, session/bracket, session/album | Live bot matches, pairings and versioned standings with references to round replays |
| interface/arena | League setup, results, replay browser and standings beside the board or above it on narrow screens |
| menu, bindings, language, settings | Pages, gameplay keys and dictionaries. Choices kept in `settings.toml` |
| view | Snapshot and Happening |
| theme | One map from `assets/themes`: models, light, music and what stands on the stage |
| voxel, clip | Read the text models and movements, build meshes, sample and blend poses |
| scene | Camera, sun, quality, and `Props`, which spawns and moves models |
| shade, cubes.wesl, finish.wesl | The one material of all cubes, the map of light on the field, the last pass over the picture |
| arena, items, eggs, bombs, flames, actors | What is on the board |
| effects | Loose particles: dust, embers, smoke, splinters, leaves. `Cloud` takes requests from any module |
| words | Antialiased lettering from the bundled font, with a bevel and depth for headings |
| stage | The clearing behind the menu and the podium of the winner |
| interface, skin | Labels and pages, and the boards, digits and signs they are painted with |
| sound | The [stereo mixer](../tools/sound/README.md) scores events, cues and travel. A single continuous source delivers live and recorded sound |

Light of fires, glowing things and thorns does not use lights of the engine. A module calls `Glow::lamp` each frame, and `shade::paint` draws all lamps into a small texture that lies over the field. The same texture darkens the ground beside solid things and below things in the air. The cost does not depend on how many bombs go off.

[`Cue`](../game/src/session.rs) is a message for things to hear that are not part of a round: moving in a menu, changing, confirming, going back and the numbers of the countdown.

## Seats and round information

Labels follow the seat when the characters change sides. The on-field panels, setup, starting corners and result use the same seat numbers. Replays identify both seats as playback. The countdown and pause panel show the board actually drawn for a random match. The gallery keeps the saved choice marked as the cursor moves. During startup a moving light and a board tip stay on screen until the last bot signals readiness.

The lower row of each panel shows pods while any remain, then switches to fuse seconds from the active rules. The clock gives its place to the countdown and a start signal lasting 0.48 seconds. Map and round captions sit alongside the number or under the top panels in a narrow window. Mechanism hints share one strip below the last row. The camera stays fixed as the clock takes over. Launch and victory captions expand in view.

## Small reactions

The jungle uses the same footfall cadence for bending grass, stirring soil and playing its surface sounds. Two bees fly along the edges, leaving room for the action. Each character cycles through three idle gestures. Nearby charges with less than 0.85 seconds left pull their gaze and shoulders down. A hot tile keeps one scorch mark that fades over 4.5 seconds from the end of the last flame. Short pollen bursts do not burn the ground.

The offscreen scene `fieldwork` records two players, first at rest, then approaching an egg and returning for the pickup after a detonation. At 60 Hz, 1,320 frames cover the sequence.

## Shrinking in short matches

If a timed match would grow thorns at both starts on the first tick,
the menu offers a choice of shrinking or time. Confirm moves the cursor
to the switch. The player can disable shrinking or choose more time.
Without a timer shrinking is dormant. The switch still remembers the
preference for a timed game. Recorded matches play their original rules.

## Recognizing guaranteed items

The display uses the visible egg tile for every guaranteed opening crate.
Both jungle styles use the same ten painted eggs. The round seed and cell
select a pattern for the intact egg, its fall and the pieces of its shell.
Even diagonally adjacent eggs differ. A replay shows the same patterns.
[Local palettes](../game/src/voxel/rewards.rs) bring out the gold ribbon
on a registered parcel or the pale tip of a gold lamp.
The little flower clasps use the same enamel as the rest of their board.
The same finish carries over to fragments. Neither the model nor the
colors reveal the upgrade inside.

## Falling eggs and pickup indicators

Falling eggs are enabled by default. A turquoise ring, a shadow and two chevrons mark the landing cell. The egg uses the current board's mesh and fragments. The event deciding who caught it comes from the simulation, so the body gesture and the two independent flights to the score panels also work during replay. A fried egg lasts 1.85 seconds.

Run the offscreen scene `eggs` at 60 Hz for 1,200 frames for four five-second takes. Each starts with a sparse board just before a warning. The movement script and a normal charge produce the four outcomes. To isolate one take use `egg_floor`, `egg_catch`, `egg_race` or `egg_fry`.

## Text and controls

The Windows user locale selects Simplified Chinese, Japanese or English on first launch. Other locales fall back to English. Each [dictionary](../assets/i18n/) is a complete set of UTF-8 strings. The installed file takes precedence over the built-in copy for its language. An edited [Chinese label file](../config/zh.toml) may still override the corresponding Chinese entries. Role names and the five actions are pipe-separated and keep the same order in each language.

Choose Settings → Controls from either the main menu or pause. Arrows or WASD navigate, Enter starts capture and Escape cancels. If another action has the new key, the two swap. The on-screen keyboard in How to play reads the same bindings as live input. Buttons for navigation, playback and pause retain their usual meanings. Match options use board IDs and bot registration names so adding another bot leaves previous selections intact. Watching a replay leaves the saved choices alone.

The offscreen scenes `customize`, `bindings` and `paused` use a temporary session. Use `--lang en`, `--lang ja` or `--lang zh` with any scene to check a specific dictionary. The ignored test `profile_survives_a_full_restart` requires a clean installation with no existing settings file.

### Controllers

Connecting a pad leaves the keyboard prompts in place. A deliberate button press or movement beyond the dead zone activates that pad. Reconnecting a pad which paused a round keeps the seat assignment. The player can resume with Start.

The live Windows window reads at most two active controllers from four XInput ports. Empty ports are checked in turn. Focus recovery and hot plugging adopt the current stick position without creating a button press. Each pad has its own held and queued switches independent of keyboard bindings. New presses reach the same action buffer as keyboard presses. The setup screen and the match panels show the active device. A single local player can use either controller.

In a `visit` input sheet use `launch 10 Pad1.A 3` to open setup, `play 4 Pad2.LLeft 16` for a stick and `play 45 Pad2.Off 30` to disconnect for half a second at 60 Hz. Mentioned ports start connected unless an Off interval starts at frame zero. Reconnecting samples all buttons still held. See [the reader](../game/examples/fixture/visit.rs) for the full list. The recorder never polls physical pads.

The [two-pad visit](../game/examples/fixture/two-pads.txt) uses one registered Basic bot in a fresh installation. Run `bomber-frames visit --file game/examples/fixture/two-pads.txt --rate 60 --frames 1400 --size 1280x720 --out films --raw --wave films/two.wav`. It switches the second seat to local input, browses boards, disconnects the second pad during play, reconnects it while A is held and resumes the match. The generated RGB stream needs about 3.9 GB.

## Round timing

Each round opens with three one-second beats at normal speed. After the deciding hit the first 0.4 seconds run in slow motion. The camera eases in and out during that interval if camera motion is enabled. Casualties and remaining hazards still settle in the simulation. Between rounds, allow 0.82 seconds for the verdict and three seconds for the next entrance, plus any wait for a driver. Space or Enter at the verdict skips to play as soon as the drivers are ready. A match point changes both the banner and the music. The timer pulses each second during the last half minute.

The result shows the longest chain per player. Credit goes to the owner of the initial charge, counting it and all descendants that actually detonated. A single charge scores zero. First contact in simulation order resolves overlapping fire. Standalone replays show a single round (1–0, 0–1 or 0–0), including after a restart.

- `series` at 60 Hz plays a ten-round first-to-five with one draw. Allow 71 seconds to reach the podium. `skip` skips the first break using Enter.
- `thirty` and `timeout` show the clock transition and a time draw.
- `eggs --rate 60 --frames 1200 --at 0` cuts together four five-second fixtures in a sparse clearing. Individual scenes are `egg_floor`, `egg_catch`, `egg_race` and `egg_fry`. The fixture seeks to just before the first warning and places the two players on either side. The simulation chooses the destination, applies the keyboard actions and decides what lands.

## Boards and skins

The workshop uses a centered 1600 × 900 space. Pointer hits use logical
window dimensions so the drawing and its controls stay aligned on a
scaled display. Keyboard and controller input feed the same editor.
The trial match keeps the original seats unless both were bots, in
which case the first seat goes to the player. It ends after one round
and restores the previous map and score. A draft does not write a replay.

The left and right controls on **How to play** switch between the controls
and the illustrated field guide. They also work while a match is paused.
Five animated examples cover bends, prisms, spray, wind and kite cords.
Custom map cards show spray outlets, bends, fixed prisms, cords and the
initial wind direction. During the countdown the field displays one hint
for each device present in that round. Plain boards have no device strip.
Drawings with three or more devices split each caption at the `|` in the
translation. Shorter sets omit the marker and use one line per caption.
Use `count --map mosaic --seed 5` for a plain board, seed 52 for wind
and cords, or seed 28 for spray and prisms. The opening scene accepts
the same seed. Both default to 5. For a full countdown without moving
anyone, record `count --map jungle --at 0 --rate 60 --frames 180`.
Replace `jungle` with a board ID and use `--wide` for the longer rooftop.

A `breeze_warning` plays a whistle on the upwind side one second before
`breeze` crosses the board. A `wind_over_line` event plays an upward
slide at the crossing and sends a small chevron toward the landing cell.
`prism` adds a high strike over a dry explosion. A simultaneous
`fizzle` for that same bomb suppresses both the impact light and strike.
An off-board nozzle rotates toward the cells that will become wet.
`spray_warning` and `spray_fade` have opposite pitch contours and precede
`spray_on` and `spray_off`. `fizzle` replaces the normal detonation on a
wet tile. At most one such hiss per side plays each frame. On Cloud Steps
the clouds travel during the warning and the last drops shrink before
the tiles dry. In the last second, blue strips at both edges of each wet tile
shrink toward the near side. The tile stays wet until its bright outline
disappears and the valve clicks shut. Drains in Porcelain Baths and
blades in Paper Pinwheel use the same two openings and rotation as a curved
billiard rail.

Deathmatch panels use the simulation's current points, return timer, shield
and remaining time. The clock sound follows the displayed second, including
during replay. A three-note cue marks overtime. In the tournament, archives
without a Deathmatch time limit retain the classic round-based score.

To record a prism impact and a gust, save a drawing and try it against another local
seat, run the following example in a disposable installation. Start with
empty `maps/`, two keyboard players, the jungle selected and default keys.
Copy [workshop.txt](../game/examples/fixture/workshop.txt) there first.
The input sheet saves one new file. It ends by browsing the saved card,
Windsock Square and Random mosaic.

```text
bomber-frames visit --installed --file workshop.txt --rate 60 --frames 1785 --size 1280x720 --out films --raw --wave films/workshop.wav
```

The fixed-map draw excludes custom files and Mosaic. A Mosaic round
prepares a new drawing before creating drivers, world and replay. The
recorded layout travels with the replay. To audition its music and the
workshop cues separately, run the `bomber-sound` example with `mosaic`.
Use `mechanisms` for wind, `duel` for action, clock, prism and spray cues,
and `pairings` for the individual contact sounds on paired boards.

Left and right on the map row cycle through boards. Enter opens a three-picture carousel. Browse with ← / → or A / D. The centre card previews a board. If it has two layouts, ↑ / ↓ or W / S switches the highlighted size. Enter confirms it. Escape leaves the current choice unchanged. Random picks a card, including alternative skins, then a size, once for the whole match. Use `bomber-frames maps` to exercise keyboard browsing.

For a new choice, add a 7:5 board crop to `assets/ui/map_ID.png` and supply `map_ID` and `blurb_ID` in each language file. Separate lines with a vertical bar. For a second layout add `assets/ui/map_ID_wide.png`, `map_ID_wide` and `blurb_ID_wide`. The carousel can use `group_ID` for the shared name and `size_ID` and `size_ID_wide` for the two buttons. The post office uses a muted piano, brushed paper and a desk bell.

Crescent Billiards has a four-beat walking bass, felt footfalls, and separate rack and gold-ball sounds. A `feature` event with the value `bend` plays a double rail click at the curve. The offscreen fixture `bank --map cue_hall` feeds mirrored keys to the two starting players at different times. Use 60 Hz.

In Porcelain Baths the glazed floor reflects a shorter flash to keep players visible across the water.

A theme with `style = "letters"` keeps smooth scenery and block-built players. It leaves moving charges, pickup models, flame cells and tongues on burning crates to the map's display system. The shared display clears the previous models on transitions. In Letterpress the sound layer reads each break on the printing tracks from the rules. Only the first break on a track in each frame drops the press. A gold X adds a chime to the rattle of loose type. The pickup letters B, F and S stand for capacity, fire range and speed.

Shadow Theatre uses wood and paper footsteps, a lacquer case and a paper lantern.

Low Tide Docks treats water as an interior wall. The surf is a stereo effect on the match clock. A wash can wait for a gap between explosions. No new wave starts in the final thirty seconds. Both crate and buoy sounds come from the ordinary break event.

On Kite Hill, a `snag` feature event immediately follows `Stop` for the same charge. Only the catch sounds. Its pitch starts high, dips and settles as the line recoils. A quick charge gets a higher, shorter note. A separate stop still plays the ordinary impact. The first blast retains its weight. Further blasts within 160 ms play more softly so the line remains audible.

Rainy Rooftops leaves two open kicking lanes. A charge under a runner briefly shows its icon at the same ground position. This fades out as the runner steps away and stays off for throws in flight. A stroke in the kicker’s color points in the direction of impact for 0.2 seconds. A thin rim follows the rolling shell, first in the same color, then in white.

Boards are discovered on startup. Each optional board needs [its layout](maps.md) in `config/maps`, a theme with the same ID, and the models referenced by that theme. The second layout shares the map card and uses `ID_wide` in saved settings. Only the original board has two skins, `jungle` and `jungle_pixel`. Both use exactly the same rules. Selecting a board replaces the geometry and both interpolation snapshots before any bot can start.

Use `--map ID` and optionally `--wide` in the game or in `bomber-frames opening` or `basic`. The F5 reload keeps the board selection. A replay chooses the recorded board and layout automatically. A replay of the original board may be rendered with either skin. The floor cache includes size, so changing layouts in place also replaces the border. `Frame::field` uses the size in the snapshot for the minimum field of view. The light map covers the entire 17×9 board with its border.

Register board systems in `features::install` and add them to `MapFeatures`. Read the current state in `Snapshot.features` and place models using `Snapshot::tile`. The same hook runs in the window and in offscreen recordings. Use stereo `ID_battle.wav` and `ID_tense.wav` of equal duration. When the pair is incomplete the mixer uses the original pair together to preserve phase.

## Surface styles

Set `style = "smooth"` (the default) or `style = "pixel"` before the first table in a theme. The title and podium always use smooth scenery. The cast always uses the block mesher. A change of style rebuilds the board and keeps meshes of both styles in separate cache entries. The same text models drive both paths, including broken pieces and particles.

[voxel/smooth.rs](../game/src/voxel/smooth.rs) exposes `smooth_meshes(model, palette, cut)` with the same inputs, attributes, units and pivot order as `voxel::meshes`. It joins exposed corners, relaxes the surface, averages normals and computes occlusion. Use `Faces::Front` only for ground tiles on this path. The fourth components of Facing and Trait hold the inlay number and gloss. Both may be ignored with a simpler material. A new style needs a variant in `theme::Style` and a builder in `Kit::make`.

Register optional map systems with `app.add_systems(Update, draw.in_set(MapFeatures))` in the display plugin. This set runs inside Present after the board and before particles and lighting. Use Props, Snapshot, Happening and Glow as elsewhere.

## Pictures without a window

`bomber-frames` runs the real game with its own clock and prepared keys and writes PNG files. `bomber-icons` takes the pictures of the interface from the models again. Both draw on the processor, or on the graphics card with `--gpu`. Run them from the root of the repository.

```powershell
cargo build --release --locked -p bomber-game --examples
target/release/examples/bomber-frames.exe title --size 1920x1080 --out dist/frames
target/release/examples/bomber-frames.exe chain --at 4.95 --frames 60 --rate 60 --out dist/frames
target/release/examples/bomber-frames.exe replay --file replays/1-1-0-3-150-0.json --every 30 --frames 40 --out dist/frames
target/release/examples/bomber-icons.exe
```

The GPU fixture uses the desktop graphics backend by default. Add `--dx12` to force DirectX. Use `--map jungle_pixel` to inspect the block version. With `--bench 480`, the fixture measures consecutive updates without PNG readback after 48 settling frames. Use `--quality high`, `medium` or `low`. Run `bomber-icons dist/frames --gallery` for a contact sheet of all models.

The scenes are listed in `scene` of [bomber-frames.rs](../game/examples/bomber-frames.rs).

- `visit --file keys.txt --rate 60` starts at the title. A line such as
  `launch 30 Enter 3` presses Enter on frame 30 for three frames. Use
  `play 6 D 13` for a move in every round, or `play/2 6 D 13` only in
  round two. The other clocks are `break` and `result`. Use the names
  from [visit.rs](../game/examples/fixture/visit.rs). To test the local
  opponent list and saved settings, add `--installed` in a disposable
  copy of the game. It reads and writes the usual profile there.
- `stress --size 3840x2160 --rate 60 --quality high --bench 480 --gpu` places ten charges in an intact seeded board, then runs the actual rules for each 48-tick cycle. Timing includes the mixer and all rendering passes. A GPU fence retires the preceding submission each frame. Results show elapsed milliseconds per frame and nearest-rank p99 without presentation or image readback.
  Add `--trials 3` for three measurements on the same board. Each has its own settling cycle, cleared timers and 480 consecutive intervals. The three lines report separate mean and p99 values. Use `--map rooftops --wide` for the long street.
  Some fixed boards have fewer than ten connected open cells. The fixture keeps the crates intact and starts the extra charges in flight over a pillar. Only the first fuse expires in the cycle. A probe checks that each incoming charge lands on live fire in an empty cell and all ten detonate. The log reports the number of such landings.
  High quality keeps Gaussian shadows at 3072 texels, bloom and the full particle count. At a physical target size of at least 3200 by 1800 the [final pass](../game/src/finish.wesl) smooths changes in contrast using four neighbours at native resolution. Smaller high-quality targets use four-sample MSAA. Resizing updates both the camera and the filter. The timing fixture uses the same path as the game.
- `keys80`, `keys96`, `keys112` and `keys128` run the same [two routes](../game/examples/fixture/handling.rs) at 4.0, 4.8, 5.6 and 6.4 cells a second. One player turns, places, doubles back, kicks and follows. The other throws over a pillar, turns and brushes past the landing cell. Capture six seconds at 60 Hz. [Input tests](../game/src/session/controls.rs) verify those routes, first-frame intent, first simulated motion and first visible center displacement separately.
- The end of the countdown accepts taps for the configured placement buffer (six steps by default). Starting or resuming with Enter keeps that key out of the first action. Regaining focus restores held directions without interpreting a held bomb key as a fresh tap.
- `basic` and `duel` start two installed Basic bots, or a keyboard script against one Basic. `--seed 120 --through-result --rate 60 --frames 1800` stops 0.9 seconds into the result or at the frame cap. From a test installation, add `--name round --out films --raw --wave films/round.wav` to get consecutive RGB24 frames in `films/round.rgb`, a sample-locked stereo track, and event times on stdout. A 30-second 1280×720 stream needs 4.98 GB before encoding.
- `stress --rate 60 --frames 90 --wave chain.wav` records a single chain with stereo audio from the game decoder. Each picture has 400 sample pairs at 24 kHz. No audio device opens during offscreen recording. Live output latency also depends on the operating system and sound hardware.
- In a real window, press F4 or launch with `--frame-times`. `logs/frame-times.tsv` records focused frame intervals, including any wait for vertical sync, in groups of 300. Toggle off to finish a partial group.

Positions are in cells, x to the right and y down, with (0.5, 0.5) in the middle of the first cell. `Snapshot::ground` and `Snapshot::tile` turn them into world positions, with the middle of the field at the origin and one unit per cell. Durations are in seconds of round time. They stand still during a pause and follow the playback speed. After a round is decided the board freezes, but `now` and all ages keep running, so that a winner can celebrate.

## Snapshot

| Field | Meaning |
| --- | --- |
| features | Current board features from the simulation |
| round | Changes with every new board, also after a restart. Use it in the key of any entity |
| phase | Menu, Loading, Ready (countdown), Play, Break (round decided), Over (match decided). Menu also while the result of a match is shown |
| now | Round time |
| clock | Time since the board was put up, countdown included |
| waiting | Time until the start, before it |
| size, unit, tiles | Field size, subunits per cell, and every cell including the boundary with its kind |
| actors | One entry per seat, dead or alive |
| bombs, flames, items | What is on the board |
| burning | Boxes on fire with the time until they are gone |
| eggs | Landing cells with seconds remaining. The final 0.72 seconds carry the downward motion and its stereo cue |
| warnings | Cells about to grow thorns with the time until then |
| debug | Whether annotations are switched on |

**Actors** have seat, role, position, facing, pending local input (`intent`), walking speed and the distance covered on foot (`travel`, for matching steps to the ground). `pose` is the single most telling pose with its `age`: Stand, Walk, Push (against a pillar), Place, Kick, Throw, Win or Dead. Place, Kick and Throw take over for 10, 12 and 18 ticks. For blending, `stance` holds what the legs do below such an act, and `deed` the latest act with the time since.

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
| egg_warning | Landing cell | ticks to touchdown |
| egg_land | Landing cell | item if delivered. Each successful catch also emits a pickup |
| egg_fry | Burning landing cell | |
| feature | Board element | feature and any motion details |
| pickup | Player | seat, item |
| burn | Pickup | seat (owner of the fire), quick, item |
| dud | Charge that vanished after a death | seat (owner), id, quick |
| death | Player | seat |
| warning | Cell | ticks until it grows |
| thorn | Cell | |
| end | Winner, or the middle after a draw | seat (winner) |

A thorn silently removes whatever was in its cell. A dud can be in the air, in which case its position is the start of the current hop.
