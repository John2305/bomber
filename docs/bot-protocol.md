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

Reply ready within thirty seconds, Windows may hold a program back for ten the first time it is started. Other lines before it are skipped. The first round starts when every bot is ready, also in live play. The host sends round once per round, with no reply expected. A seat keeps its number across starting-corner changes. The same process serves the whole match, so it may remember earlier rounds. Discard any previous plan. An answer still owed for the previous round is dropped on arrival, and the first observation of the new round follows it.

## Observations

The host sends a state before tick zero and normally every four ticks. The game uses the following fields.

| Field | Meaning |
| --- | --- |
| type, tick, time_left, you | `state`, current tick, remaining ticks or null, seat index |
| grid | Eleven strings of thirteen cells. Floor `.`, pillar `#`, box `+`, guaranteed box `E`, burning box `x`, thorns `^` |
| burning | Objects with x, y and left in ticks |
| items | Objects with x, y and kind (`bomb`, `fire` or `speed`) |
| bombs | Objects with id, x, y, px, py, owner, fire, fuse, quick, state, dir, land |
| flames | Objects with x, y, left, quick. Overlap is possible |
| players | Objects with seat, px, py, dir, moving, alive, bombs, bombs_free, fire, speed, quick_left, pushing |
| thorns | Objects with x, y and `in` ticks until growth |
| pending | This seat's queued actions with their effective tick, move, alt and bomb |
| events | Events since the previous observation, see below |

Position fields px and py use integer subunits. Divide by unit and round down for cell coordinates. Speed is subunits per tick. A charge can be `rest`, `slide` or `air`. Its dir is null at rest. During flight, land gives x, y and left for the current hop. Otherwise land is null. Pushing is the direction of a supported throw or null. No concealed item, seed or opponent queue is transmitted.

Every event has tick, kind, cell x and y, and the exact position px and py. The other fields are seat, id, item, quick, dir, arms, land, ticks and egg. Fields that do not apply are null. Expect further kinds and fields in later versions and ignore those you do not know. The [display interface](display.md) explains each kind and its fields. Relevant for play are `place`, `throw`, `bounce`, `land`, `kick`, `stop`, `explode`, `break`, `reveal`, `pickup`, `burn`, `dud`, `death`, `warning` and `thorn`.

Reply once, echoing the observation tick.

```json
{"type":"act","tick":120,"move":"right","alt":null,"bomb":false,"note":"Opening a path"}
```

Use up, right, down, left or stay for move. The optional alt is a backup direction. A true bomb is one press. Walking and placement implicitly handle kicks and throws. The optional note displays up to 40 characters. An action for tick 120 takes effect at tick 128 at the earliest. Movement continues until replaced.

## Timing and results

Live play advances without waiting. At the effective tick, a missing reply counts as late. The previous movement continues without a press. The late response is ignored, and new observations are withheld while the old one is outstanding. When only bots play on the display, the round waits for each answer like batch play does, so the playback speed does not change the result. Batch play waits up to 1,000 ms per decision by default, or 50 ms with `--strict`.

An unreadable line in place of a reply counts as one error and schedules stay for that decision. The real answer may still follow and is dropped. Replies to earlier observations are dropped without counting. Blank lines are skipped. A line longer than 1 MiB is unreadable.

A crash forfeits the round. The host restarts that seat next round. Three crashes forfeit the match.

```json
{"type":"round_end","winner":0,"reason":"survival","score":[3,1]}
{"type":"match_end","winner":0,"score":[3,1]}
```

Round reasons are survival, draw, time and forfeit. A null winner means no winner. A fixed round budget can also end a series before the win target. Exit on match_end or end of input.
