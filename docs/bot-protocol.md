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

Read `rules.width`, `rules.height` and `rules.spawns` on every `hello`. Additional boards include `rules.map` with the string `id`, string `theme`, boolean `wide`, public [layout rows](maps.md) and static `features`. The layout omits hidden contents. `rules.boxes` gives the effective paired crate count for the selected mode. Use the live grid for actual obstacles. Both Jungle styles omit `rules.map` and state `features`.

Plan the opening from the live `grid`. A fixed crate in a drawing may appear as either `+` or `E` in a round. Each `E` reveals an upgrade after the flames clear. The two starts have matching contents in mirrored marked crates within six steps. The marked positions can change between rounds even when the layout stays the same. The `eggs` switch controls later falling deliveries only.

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
| features | Optional map state. May be an empty object on static boards. |
| duel | Present only in [Deathmatch](#deathmatch). Contains public scores and clocks. |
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

Detect mechanisms from `rules.map.features`, including on generated and saved boards. All coordinates and group numbers start at zero. Use `grid` to track broken crates and growth. A `G` in the layout starts as an `E` in the grid.

On `cue_hall`, `rules.map.features.grooves` is an array such as `[{"at":[2,2],"ends":["left","down"]}]`. Directions name edges of the cell. Entering from the left while rolling right turns the charge down. Rolling up turns it left. For any other entry keep the incoming direction. Apply the turn at the center, including for an initial kick there. A `feature` event with `feature="bend"` reports the charge id, its owner in `seat`, `quick` and the new `dir`. A blocked exit produces a normal stop.

**Prisms.** `rules.map.features.prisms` lists fixed `[x,y]` cells. Each is a `#` that cannot support a throw. A roll that reaches any point detonates in the previous cell, possibly on the initial kick. A `prism` feature event gives the post in `x,y`, the detonation cell in `land`, the incoming `dir`, the charge `id`, its owner in `seat` and `quick`. Use the local spray state to determine whether this creates fire.

On `letterpress`, `rules.map.features.letterpress` supplies two `rows` and two `columns`, all zero-based. They contain only breakable boxes at the start. Use the usual grid and flame fields for decisions. `letters` is a display style, so the protocol still uses `#`, `+` and `E` for solid cells. The gold inlay does not generate events.

**Spray.** Read `rules.map.features.spray` for the ordered groups of cells and four durations in ticks. At tick zero group 0 is next. Every cycle starts dry. The group index is the whole cycle number modulo the group count.

```json
{"groups":[[[2,2],[10,8]],[[4,2],[8,8]]],"wet":360,"dry":240,"warning":90,"fade":60}
```

`state.features.spray` might be `{"group":1,"wet":false,"left":12}`. No cell is wet then. Group 1 starts in 12 steps. During the wet phase the index identifies the active cells. At zero the phase switches immediately. Predict the phase at detonation, including the step when the phase changes. Fuses keep running through water. Active spray clears existing fire, blocks rays before the wet cell and suppresses explosions inside it.

The `spray_warning`, `spray_on`, `spray_fade` and `spray_off` feature events give the first cell of the affected group in `x,y` and the remaining phase time in `ticks`. The off event names the group that just stopped. A `fizzle` event replaces the explosion of a wet charge. Its fields are `x,y`, `seat`, `id` and `quick`.

**Permanent water.** `~` in `rules.map.layout` and `grid` blocks walking, sliding, fire and landing at all times. Boats are decorative.

**Kite lines.** `rules.map.features.lines` describes edges. For example, `{"at":[2,0],"dir":"right","len":7}` covers gaps between columns 2 and 3 in rows 0 through 6. A `down` edge extends to the right. Check both directions after choosing a rolling exit. A catch produces a `stop` followed in the same tick by a `snag` feature event. It has the final cell, charge `id`, owner `seat`, `quick` and `dir` pointing across the cord. A refused kick starts no motion and produces neither event. Fire, players, throws and gusts can cross the line.

**Wind.** `rules.map.features.breeze` gives the two `anchors`, initial `dir`, `period` and `warning`. Read `state.features.breeze` for the upcoming direction and `left`. At 1 the next step shifts players and grounded charges by one cell if there is space. A gust crosses a cord and can trigger an impact against a prism. The `breeze_warning` and `breeze` feature events carry `dir`. The warning includes `ticks`. A grounded charge carried across a kite line produces one `wind_over_line` feature event. It includes the starting cell in `x,y`, destination in `land`, charge `id`, owner `seat`, `quick` and gust `dir`. Blocked charges, airborne charges and players produce no such event.

When predicting a roll, take the groove exit first, test the outgoing edge for a cord, then test the destination for a prism. A protected face catches the roll. On an exposed face, check the spray at `land` on the impact tick. A `prism` event and a `fizzle` for the same charge can arrive together. A gust can put a resting charge on a groove. Its next kick chooses the exit.

On `rooftops`, the same ID covers 11 by 9 and 17 by 9. On [Mosaic](maps.md#mosaic-workshop), `rules.map.id` is `mosaic` on all three sizes. A seed gives either a plain field or one of the seven pairs of mechanisms used on the fixed boards. Read the geometry and features from each new `hello`.

[Workshop drawings](maps.md#drawing-a-board) use the same messages. Identifiers start with `custom_`. A drawing can combine any number of supported mechanisms. A playtest uses `custom_preview`. Always read the current geometry from `hello`, even if a filename or preview ID looks familiar.

If the rules or geometry change between rounds, the host starts a fresh process and sends another `hello`. An unchanged board can reuse the process. Always accept a first `round` with an existing score or a round number greater than one. The host owns the score and the starting rotation.

## Deathmatch

`rules.duel` is true for a single timed round of Deathmatch. Omission means Classic. The usual action and observation cadence continues while a player is down. Keep replying. An idle action avoids carrying an unwanted press into the return tick.

| Field in `state.duel` | Meaning |
| --- | --- |
| `home` | Original starting cells in seat order, including rotation. |
| `score` | Knockout points per seat. An opponent's self-inflicted death also awards one point. |
| `respawn`, `shield` | Remaining ticks per seat until a return or loss of protection. |
| `self_kills`, `streak`, `best` | Self-inflicted deaths, current run and longest run per seat. Only earned knockouts count toward a run. |
| `left`, `overtime` | Remaining ticks in the current period, also exposed as `time_left`, and whether the period is overtime. |

On a `death`, check `players[seat].alive` before pursuing. A return after two seconds produces a `respawn` feature event with `seat`, the cell in `x,y` and the shield time in `ticks`. The player retains upgrades and gains a 90-tick shield. Successful placement, a kick or a throw cancels it. The first lead during a one-minute overtime wins. An equal trade lets play continue. At match end the series score still counts round wins. See [Deathmatch rules](rules.md#deathmatch).

## Timing and results

Live play advances without waiting. At the effective tick, a missing reply counts as late. The previous movement continues without a press. The late response is ignored, and new observations are withheld while the old one is outstanding. When only bots play on the display, the round waits for each decision until its deadline while rendering continues.

Batch play accepts replies within `offline_ms` (30,000 ms by default) or `reply_ms` (50 ms with `--strict`). A late decision is counted once and discarded. Before advancing the simulation, both batch modes wait for the outstanding response or the process to exit. A silent process that stays alive will stall the batch.

An unreadable line in place of a reply counts as one error and schedules stay for that decision. The real answer may still follow and is dropped. Replies to earlier observations are dropped without counting. Blank lines are skipped. A line longer than 1 MiB is unreadable.

A crash forfeits the round. The host restarts that seat next round. Three crashes forfeit the match.

```json
{"type":"round_end","winner":0,"reason":"survival","score":[3,1]}
{"type":"match_end","winner":0,"score":[3,1]}
```

Round reasons are `survival`, `draw`, `time`, `overtime` and `forfeit`. A timed decision may name a winner. A null winner means no winner. A fixed round budget can end a series before the win target. Exit on `match_end` or end of input.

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
a blast as a stationary cross, so kicks, wind and chain reactions
can fool it. Even harmless fire can ignite a real bomb.

The `pending` array describes inputs already sent. With the default timing,
at tick 404 it can contain the inputs for ticks 404 and 408. A reply to this
observation is for tick 412. The player may move to another cell before
that press lands. Here are two queued inputs.

```json
{"pending":[{"tick":404,"move":"left","alt":null,"bomb":true},{"tick":408,"move":"right","alt":null,"bomb":false}]}
```
