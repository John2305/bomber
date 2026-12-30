# External bot protocol 1

Each seat runs its own child process. Put a [bot.toml](../bots/basic/bot.toml) in an immediate child of `bots/`. Supply name, command, author and version. The command is an array with the executable first, followed by arguments. An executable in the bot folder takes priority over a command on PATH. The process starts in its own folder. To include other folders, use the ignored file `bots.local.toml` in the working directory.

```toml
folders = ["extra/first", "extra/second"]
```

A folder whose description cannot be read is left out of the list. The reason goes to standard error and to `logs/host.log`.

Exchange one UTF-8 JSON object per line over standard input and output. Flush after each response. Send logs to standard error. The host writes separate seat logs. The [message types](../protocol/src/lib.rs) and [basic bot](../bot-basic/src/main.rs) demonstrate the exchange.

## Startup

The host sends a hello with protocol 1, game `bomber`, a zero-based seat, timing and the complete numeric and list settings from [rules.toml](../config/rules.toml), including the current menu choices. The following example abbreviates the rules.

```json
{"type":"hello","protocol":1,"game":"bomber","seat":0,"timing":{"tick_rate":60,"decide_every":4,"act_delay":8,"reply_ms":50},"rules":{}}
{"type":"ready","name":"Basic","version":"0.1.0"}
{"type":"round","round":1,"score":[0,0],"seat":0}
```

Reply ready within `rules.ready_ms` (30 seconds by default). Other lines before it are skipped. The first round starts when every bot is ready, also in live play. The host sends round once per round, with no reply expected. A seat keeps its number across starting-corner changes. The same process serves the whole match, so it may remember earlier rounds. Discard any previous plan. An answer still owed for the previous round is dropped on arrival, and the first observation of the new round follows it.

Read `rules.width`, `rules.height` and `rules.spawns` on every hello. On additional boards, `rules.map` contains the string `id`, string `theme`, boolean `wide`, public `layout` rows and static `features`. See [map symbols](maps.md). Use the state grid for actual obstacles. The layout does not include any random choices. A match uses one board throughout. Both original jungle styles omit `rules.map` and state `features`.

## Observations

For example, here are the map-related fields from a minimal test board with a central guaranteed box, no random boxes and one pillar pair. Coordinates start at (0,0) at top left and increase right and down. Other fields are omitted for clarity.

```json
{"type":"hello","rules":{"width":7,"height":5,"spawns":[[0,0],[6,4]],"map":{"id":"example","theme":"example","wide":false,"layout":["__.....","_#.....","...E...",".....#_",".....__"],"features":{}}}}
{"type":"state","tick":0,"you":0,"grid":[".......",".#.....","...E...",".....#.","......."],"features":{}}
{"type":"act","tick":0,"move":"right","bomb":false}
```

The host sends a state before tick zero and normally every four ticks. The game uses the following fields.

| Field | Meaning |
| --- | --- |
| type, tick, time_left, you | `state`, current tick, remaining ticks or null, seat index |
| grid | One string per row, one character per column. Floor `.`, pillar `#`, box `+`, guaranteed box `E`, burning box `x`, thorns `^`, water `~` |
| features | Optional map state, an empty object when the selected additional board has no moving parts |
| burning | Objects with x, y and left in ticks |
| items | Objects with x, y and kind (`bomb`, `fire` or `speed`) |
| eggs | When enabled, pending neutral deliveries with x, y and left in ticks. An empty array means no marker is active |
| bombs | Objects with id, x, y, px, py, owner, fire, fuse, quick, state, dir, land |
| flames | Objects with x, y, left, quick. Overlap is possible |
| players | Objects with seat, px, py, dir, moving, alive, bombs, bombs_free, fire, speed, quick_left, pushing |
| thorns | Objects with x, y and `in` ticks until growth |
| pending | This seat's queued actions with their effective tick, move, alt and bomb |
| events | Events since the previous observation, see below |

Position fields px and py use integer subunits. Divide by unit and round down for cell coordinates. Speed is subunits per tick. A charge can be `rest`, `slide` or `air`. Its dir is null at rest. During flight, land gives x, y and left for the current hop. Otherwise land is null. Pushing is the direction of a supported throw or null. No concealed item, seed or opponent queue is transmitted.

Every event has tick, kind, cell x and y, and the exact position px and py. The other fields are seat, id, item, quick, dir, arms, land, ticks and egg. Fields that do not apply are null. Expect further kinds and fields in later versions and ignore those you do not know. The [display interface](display.md) explains the common events. Relevant for play are `place`, `throw`, `bounce`, `land`, `kick`, `stop`, `explode`, `break`, `reveal`, `pickup`, `burn`, `dud`, `death`, `warning`, `thorn`, `egg_warning`, `egg_land` and `egg_fry`.

Reply once, echoing the observation tick.

```json
{"type":"act","tick":120,"move":"right","alt":null,"bomb":false,"note":"Opening a path"}
```

Use up, right, down, left or stay for move. The optional alt is a backup direction. A true bomb is one press. Walking and placement implicitly handle kicks and throws. The optional note displays up to 40 characters. An action for tick 120 takes effect at tick 128 at the earliest. Movement continues until replaced.

## Falling eggs

An enabled host includes `rules.eggs = true` and `rules.egg_timing` on hello. With deliveries off, the host omits both fields and the state omits `eggs`. Treat missing fields as off. The rules for [landing and collection](rules.md#falling-eggs) apply on all boards.

The default `egg_timing` object uses whole seconds and cell distances.

```json
{"first_seconds":40,"gap_seconds":[8,12],"notice_seconds":3,"min_distance":3,"max_difference":2}
```

The first marker appears at `(first_seconds - notice_seconds) * tick_rate`. The next interval between landings is private and lies within the inclusive range `gap_seconds`. A skipped landing still advances the schedule.

For instance, a state at tick 2220 can include `"eggs":[{"x":6,"y":4,"left":180}]`. The item lands during the step that advances tick 2399 to 2400. The `egg_warning` event gives the target and original countdown in `ticks`. Only `egg_land` reveals the `item`, which is null for a wasted delivery. On existing fire, `egg_fry` replaces `egg_land`. A same-step `pickup` or `burn` can remove the item before the next observation. The `egg` flag on a box break still describes a guaranteed box.

## Map details

The optional `feature` event uses the additional string field `feature` to name a map interaction. Its coordinates give the cell involved. The optional `id` identifies a charge and `dir` describes its exit or the edge involved. Ordinary events omit this field. Ignore unknown interactions.

On `post_office`, `rules.map.features.sorting` gives the middle cells of the two sorting lanes as [x,y] pairs. They offer normal two-cell throws in both directions. Starting boxes marked G in the layout appear as E in the live grid. No additional action is needed for a bounce. A thrown charge tests its target again on touchdown.

On `cue_hall`, `rules.map.features.grooves` is an array such as `[{"at":[2,2],"ends":["left","down"]}]`. Directions name edges of the cell. Entering from the left while rolling right turns the charge down. Rolling up turns it left. For any other entry keep the incoming direction. Apply the turn at the center, including for an initial kick there. A `feature` event with `feature="bend"` reports the charge id, its owner in `seat`, `quick` and the new `dir`. A blocked exit produces a normal stop.

On `bathhouse`, `rules.map.features.curtains` lists edges. For example, `{"at":[2,0],"dir":"right","len":7}` covers the gaps from column 2 to 3 in rows 0 through 6. A `down` edge extends to the right instead. Test both directions before entering the next cell. A `feature` event with `feature="steam"` reports the last burning cell in `x,y`, the outgoing direction in `dir`, the charge `id`, owner `seat` and `quick`.

On `letterpress`, `rules.map.features.letterpress` supplies two `rows` and two `columns`, all zero-based. They contain only breakable boxes at the start. Use the usual grid and flame fields for decisions. `letters` is a display style, so the protocol still uses `#`, `+` and `E` for solid cells. The gold inlay does not generate events.

On `shadow_theatre`, each entry in `rules.map.features.screens` describes a hinge. For `{"pillar":[1,1],"at":[2,0],"dir":"left"}` the initial gap is between (2,0) and (1,0). The other position is `down`, between (2,0) and (2,1). Both normals point from `at` toward the pillar. Each state's `features.screens` gives the matching poses in the same order, e.g. `{"dir":"left","left":17}`. Zero ticks left means idle. Hits reset the timer to `rules.flame` before the tick's cooldown. At expiry, change axes and take the sign toward the pillar on the new axis.

A `screen` feature event identifies the incoming ray by `x,y` (last burning cell), `dir`, `id`, `seat` and `quick`. `ticks` includes the current tick. The `pivot` feature event reports `at` in `x,y` and the new normal in `dir`. Both use `land` for the pillar coordinates.

On `dockyard`, `~` in both `rules.map.layout` and `grid` means permanent water. Exclude it from walking, slide predictions, fire and landing cells. Only a `#` pillar permits a throw. Boat positions are decorative. There is no new event or changing feature state.

On `kite_hill`, `rules.map.features.lines` uses the same `at`, `dir`, `len` geometry as a curtain. Test from either side after choosing a rolling exit, including the very first kick. A catch produces a `stop` followed on the same tick by a `feature` event with `feature="snag"`, the final cell, charge `id`, owner `seat`, `quick` and `dir` pointing across the cord. A refused kick starts no motion and produces neither event. No dynamic feature state is required.

On `rooftops`, read `rules.width`, `rules.height` and `rules.map.layout` at the start of each round. The same ID covers 11 by 9 and 17 by 9. Rows consisting entirely of `_` start clear. Use the live grid and charge motion for subsequent predictions. Rain reflections require no extra event or feature state.

On [Mosaic](maps.md#mosaic-workshop), `rules.map.id` is `mosaic` on all three sizes. The board may combine several mechanisms. Read all entries in `rules.map.features` independently. Public terrain and the full starting layout arrive in `hello`. Dynamic panel poses arrive in `state.features.screens` in the same order as the hinges. Use the live `grid` for destroyed crates and walls. A `G` starts as an `E` in the grid.

On `windsock`, Mosaic and drawings, read the following entries when present. Coordinates are cells. All times are simulation ticks. Empty arrays and inactive optional features may be absent.

| Opening in `rules.map.features` | Live information |
| --- | --- |
| `cheese` lists cells | A `+` breaks and passes fire. The burning `x` still passes fire. |
| `shutters` lists objects with `at` and `dir` | Fire traveling opposite to `dir` can open the `+`. Check the grid before applying this rule. |
| `breeze` gives `anchors`, initial `dir`, `period` and `warning` | `state.features.breeze` gives the upcoming direction and `left`. At 1 the next step shifts the ground group. |
| `spikes` lists objects with `at` and `hold` | `state.features.spikes` lists surviving posts at their current `at` cells. Optional `push` has `seat`, `dir` and accumulated `ticks`. Use these cells to distinguish movable posts from ordinary pillars in the grid. |

A `feature` event named `cheese` or `shutter` identifies the crate, charge and incoming direction. A successful hit sets `land` to the crate cell and also produces one `break` for that crate. A blocked hit has no landing cell. Both `breeze_warning` and `breeze` report the direction at board center. The warning includes `ticks`. A `spike` event reports the old cell, destination in `land`, direction and pushing seat. A `spike_hit` identifies the charge in the contact cell and the post in `land`. It shares a tick with `explode` and produces no `stop`.

[Workshop drawings](maps.md#drawing-a-board) use the same messages. Identifiers start with `custom_`. A drawing can combine any number of supported mechanisms. A playtest uses `custom_preview`. Always read the current geometry from `hello`, even if a filename or preview ID looks familiar.

If the rules or geometry change between rounds, the host starts a fresh process and sends another `hello`. An unchanged board can reuse the process. Always accept a first `round` with an existing score or a round number greater than one. The host owns the score and the starting rotation.

## Objective boards

Only `treasure` and `sweep` add `rules.map.goal` and `state.objective`. Read the public starting cells, goal kind and timing from the former. Read the current race from the latter. All timers below count simulation ticks. A cell is an `[x,y]` pair.

| Field in `objective` | Meaning |
| --- | --- |
| `home` | Original starting cells in seat order, including rotation. |
| `score` | Points held or beetles remaining per seat. The series score still counts round wins. |
| `respawn`, `shield` | Ticks left before return and ticks of protection, each in seat order. A dead player may return during this round. |
| `gems` | Each has `at`, `value`, `from` and `left`. The stone can be taken at zero. |
| `bugs` | Each has `id`, `seat`, `at`, `to`, `left` and `wake`. A transfer changes the responsible seat. The hop clock `left` pauses while `wake` counts down to arrival. |

Gems and beetles are overlays. Movement still uses the terrain grid. A `feature` event with `gem1`, `gem2` or `gem3` credits its seat. A `spill` follows a scored knockout and gives the return delay in `ticks`. A `respawn` gives the protection interval. A `bug_hit` identifies the cleared bank by seat. When play continues it also gives the destination in `land` and the flight duration in `ticks`. A `bug_in` marks arrival.

## Timing and results

Live play advances without waiting. At the effective tick, a missing reply counts as late. The previous movement continues without a press. The late response is ignored, and new observations are withheld while the old one is outstanding. When only bots play on the display, the round waits for each decision until its deadline while rendering continues.

Batch play accepts replies within `offline_ms` (30,000 ms by default) or `reply_ms` (50 ms with `--strict`). A late decision is counted once and discarded. Before advancing the simulation, both batch modes wait for the outstanding response or the process to exit. A silent process that stays alive will stall the batch.

An unreadable line in place of a reply counts as one error and schedules stay for that decision. The real answer may still follow and is dropped. Replies to earlier observations are dropped without counting. Blank lines are skipped. A line longer than 1 MiB is unreadable.

A crash forfeits the round. The host restarts that seat next round. Three crashes forfeit the match.

```json
{"type":"round_end","winner":0,"reason":"survival","score":[3,1]}
{"type":"match_end","winner":0,"score":[3,1]}
```

Round reasons are `survival`, `treasure`, `sweep`, `draw`, `time` and `forfeit`. On an objective board a time decision may name a winner. A null winner means no winner. A fixed round budget can also end a series before the win target. Exit on match_end or end of input.

## Try a Python player

[Scout](../bots/scout/main.py) uses only the standard library. With Python 3.9 or later
on PATH, run this in a game folder containing the runner and the Basic player.

```powershell
.\bomber-runner.exe --left Scout --right Basic --rounds 2 --seed 1 --out scout-replays
```

If you started with a Windows package that lacks Scout, copy the whole
[scout folder](../bots/scout/) into `bots/`. The [manifest](../bots/scout/bot.toml)
uses a single array for the program and its arguments. If your interpreter is
`python3`, change just the first entry. The game only needs Python when you
choose this opponent.

Scout looks for a short escape route before it places a bomb. It treats
a blast as a stationary cross, so kicks, moving obstacles and chain reactions
can fool it. Even harmless fire can ignite a real bomb.

The `pending` array describes inputs already sent. With the default timing,
at tick 404 it can contain the inputs for ticks 404 and 408. A reply to this
observation is for tick 412. The player may move to another cell before
that press lands. Here are two queued inputs.

```json
{"pending":[{"tick":404,"move":"left","alt":null,"bomb":true},{"tick":408,"move":"right","alt":null,"bomb":false}]}
```
