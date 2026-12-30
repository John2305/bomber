# Boards

Start at [jungle.toml](../config/maps/jungle.toml). A map has one file in `config/maps`, a matching theme in `assets/themes` and a stable lowercase identifier made of letters, digits and underscores. Both jungle styles share the original board. The simulation embeds that board as a fallback.

From the game directory, run `bomber-runner --map jungle --seed 1 --rounds 2` with Basic installed. Each round changes starting corners. Add `--wide` for a second layout when available. Use `bomber-runner --verify PATH` to restore a replay. Additional boards store tapes under their map ID (with a `_wide` suffix for a second layout) and include the ID in the JSON. Keep the original filename, which encodes rotation, time, fuse and shrinking. The checksum includes board data. Replaying requires the same board.

## Objective boards

These boards have separate [win conditions](rules.md#objective-rounds). The classic gallery, random selection and Mosaic exclude them. With Basic installed, run either command from the game directory.

```text
bomber-runner --map treasure --rounds 2 --seed 47001
bomber-runner --map sweep --rounds 2 --seed 48001
```

| Board | Field | Opening |
| --- | --- | --- |
| [Treasure](../config/maps/treasure.toml) | 13 × 11 | Take the two stones near your corner, open a side path or contest the gold stone at the center. |
| [Sweep](../config/maps/sweep.toml) | 17 × 9 | Each bank is eight cells wide. Watch the arrows and time a blast for the next landing. |

The `boards.goal` table defines starting cells and timers in ticks. Treasure mirrors three starting cells through the center. Sweep mirrors the left bank and validates its paths independently. Each map needs its matching theme in `assets/themes/`. Keep the original pair for replay playback. Run `sculpt objectives` to rebuild the eight `objective_` models. Both themes also use scenery from the other installed boards.

## Mosaic workshop

Pick `mosaic` to play on a field built for the next round. The random card picks an installed board instead. Steel dies and blue pools block walking. Wooden puzzle cases of every color break the same way. A gold flower always holds a pickup. Try kicking a charge into a bend or sheltering on the far side of a spray curtain. You can walk through both the curtain and the white kite cord. The curtain stops fire and the cord stops rolling charges. A hinged panel stops fire and swings after the flames expire.

The generator picks 11 by 9, 13 by 11 or 17 by 9 and combines up to three of the ten mechanisms below. It stamps the full footprint of each mechanism and its half-turn partner, checks both starting turns and gives every playable tile a route back to the first corner. A box behind a curtain needs another approach. A one-sided crate must be reachable from the marked side. Density ranges in [mosaic.toml](../config/mosaic.toml) are percentages of the whole field. Reserved floor and required pieces take priority. Water, pillars and all crates stay in the same places for a given layout seed and generator version. Older recordings keep their original drawing.

Run `bomber-runner --map mosaic --seed 36001 --rounds 400 --layout-rounds 10 --out replays` to test forty fields ten times each. For zero-based round i, the gameplay seed is 36001 + i, the rotation is i modulo 2 and the layout seed is 36001 + floor(i / 10). Omitting `--layout-rounds` uses the gameplay seed for both. Pickups remain hidden. Replays under `replays/mosaic` carry the public drawing and validate it before playback.

For a host, call `rules.select_map("mosaic", false)?` for a preview. Call `rules.prepare_round(seed)?` before building the world, starting the drivers and opening a recording. Other map choices are left intact. Use `sculpt mosaic` to rebuild the workshop models.

## Drawing a board

Open the workshop. Pick a stamp on the left, then click the grid. A gold outline shows the cursor and a mint outline shows its half-turn partner. The two corner markers are the starts. Both exits must stay clear. A red **!** marks a blocked start, a corner without a safe turn, a cut-off tile or a conflicting stamp. Players must be able to meet and open all the boxes without relying on a lucky drop. A line of spray can block the last approach to a box.

| Task | Keyboard | Pointer |
| --- | --- | --- |
| Move, draw, erase | Arrows or WASD, Space, Delete | Click to draw, right-click to erase |
| Switch stamp, turn clockwise | Q / E, R | Choose a stamp, then Turn |
| Undo, redo | Z / Y | Undo, Redo |
| Start a blank board of the next size | Tab | Size |
| Save a new file, open a drawing | F5, F9 | Save, Open |
| Try the current drawing, go back | Enter, Escape | Try it, Back |

On a controller use the directional pad or left stick to move, A to draw, X to erase and Y to turn. The bumpers choose a stamp and the triggers undo and redo. Hold Back and tap A for size, X to save or Y to open. Start a playtest with Start. Use B to return. In the file list, move vertically between drawings, horizontally between pages and press A to open.

Place a case in the center for a guaranteed pickup. A sorting stamp installs both counters and their aisles. A bend joins the selected side and the next side clockwise. Mark curtains and cords on the edge between two tiles. A hinged screen needs four tiles, including its diagonal pillar. The dotted edge shows its second stop. To stamp type tracks, choose their intersection at least two tiles in from the edges, away from both center lines. This fills two rows and two columns. Stamps replace loose tiles. Erase a mechanism from any part of its footprint before replacing it. Undo also restores the previous drawing after changing size or opening another file.

Saving creates a single file such as `maps/sketch_0001.toml` alongside the game, using the next free number. Send that file to another player. They can put it under `maps/` and restart the game to play it, or open it in the workshop to edit it. To remove the board, move the file out of `maps/`. Keep the Mosaic theme installed. Replays already contain the drawing.

Use a filename with 1 to 48 lowercase ASCII letters, digits and underscores before `.toml`. Avoid device names and the reserved ending `_wide`. For example, `maps/river.toml` appears to bots as `custom_river`. Try `bomber-runner --map custom_river --rounds 2` to play from both corners. Malformed, linked or oversized files (over 64 KiB) are skipped. A drawing contains only `layout` and optional `features`, with fixed tiles and one of the three Mosaic sizes. The game supplies the theme, rules and hidden contents.

## Workshop collection

Four drawings have their own cards. Each uses the same tiles, mechanisms and drop counts as its workshop playtest. The inlays on the wooden lids are decorative.

| Board | Field | Opening idea |
| --- | --- | --- |
| [Paper Pinwheel](../config/maps/pinwheel.toml) | 11 × 9 | Follow the bent pools toward the flower. If a screen catches fire, head for its next stop before the other player gets there. |
| [Cloud Steps](../config/maps/cloudstep.toml) | 13 × 11 | Walk through the two curtains on the middle landing. Use the screens on the upper and lower landings to change your cover. |
| [Shuttle Bridge](../config/maps/shuttle.toml) | 17 × 9 | Throw over the sorting counters on the middle bridge, or kick along a side bridge and let a kite cord catch the charge. |
| [Windsock Square](../config/maps/windsock.toml) | 11 × 9 | Send a flame through the cheese by your start. Place a charge next to the arrowhead. Follow the blue dials and push a spiked post into a kicking lane. |

To edit one, copy its `layout` and feature tables into a new drawing in `maps/`. Leave out the theme, board header, box count, egg settings and drop counts. Rename `boards.features` to `features` in each table heading. Open the drawing in the workshop.

To remove one card, move the matching file out of `config/maps/` and the same-named theme out of `assets/themes/`. Keep both to restore older replays. The first three finishes use `atelier_rose_`, `atelier_jade_` and `atelier_ink_` respectively, including their `break_` models. Keep the shared `mosaic_` models. Run `sculpt atelier` to rebuild all three finishes.

### Windsock Square

Try the [four mechanisms](rules.md#workshop-mechanisms) separately by selecting one of the last four stamps. Each stroke creates its opposite partner. Turn the one-sided stamp to face the source of the flame. The two arrows on the crates point in opposite directions. Both wind dials point the same way. Their eight lamps count down to the gust. Erase either dial before placing a new pair. A spiked post needs space on opposite sides for a player and a destination.

Cheese and one-sided crates use `+`. Spiked posts use `#`. The two wind dials use `_`. See the [example board](../config/maps/windsock.toml) for the feature tables. New strokes and generated boards use [timings](../config/switches.toml) embedded at build time. Each drawing saves its timings. Run `sculpt switches` to rebuild the shared models. Removing the Windsock Square card leaves these stamps available in the workshop and Mosaic. Keep `switch_` and `break_switch_` models when building from source.

## File format

The theme name precedes one or two `[[boards]]` tables. The first is the default. Width and height come from `layout`, an array of equal-length ASCII rows. Use odd dimensions and half-turn symmetry. Keep the top-left corner and its two neighbors clear, and likewise for the opposite corner.

| Symbol | At generation |
| --- | --- |
| `_` | Always open |
| `.` | Candidate for a random box |
| `#` | Pillar |
| `~` | Water, a permanent wall inside the field |
| `+` | Always an ordinary box |
| `G` | A guaranteed starting box drawn from the half's capacity quota |
| `E` | Extra guaranteed box at the center, which can also be left open with `_` |

`boxes` counts both halves together, including fixed boxes and special pairs but excluding the center. Coordinates start at (0,0) at top left and increase right and down. The first half is all cells before the center in row-major order. Choose `egg_pairs` first-half dots inside the inclusive `egg_zone` rectangle [left, top, right, bottom]. Reflect them through the center. All these boxes appear as E in the live grid, just like the center box. Fill remaining pairs by shuffling the other dots. Each half has its own shuffled bag of `per_half` pickups in the order of `drops` in [rules.toml](../config/rules.toml), with guaranteed boxes filled first. In the default order, [4, 4, 3] gives four capacity, four range and three speed upgrades. The original field values in that file also serve as the embedded defaults. At load time the map supplies field values.

## Night shift

`post_office` has two sorting lanes. Break the registered parcel two cells down from the first corner (up from the opposite corner), collect the extra capacity, return one step and face the counter. Throw twice in quick succession. The second charge can bounce off the first to the far side of the next counter. A kick from a side aisle before touchdown can break the combination. The inlaid envelope marks the interception point. All motion uses the standard throw and kick rules.

To rebuild the scenery from source, run `cargo build -p bomber-runner --example sculpt`, then run the resulting `sculpt post_office` from the game directory. This replaces the matching models, including their fracture pieces. [The model format](../assets/voxel/README.md) also allows hand editing.

## Crescent billiards

On [cue_hall](../config/maps/cue_hall.toml), go two cells down from the first corner, move right one cell and leave a charge. Step back left and kick right. The ivory stripe bends the charge down and then right towards a rack of boxes. Reverse both directions from the far corner. To leave a charge in the first groove, stand two cells right of the first corner and throw down over the cushion.

Each entry in `boards.features.grooves` has a floor coordinate `at` and two adjacent sides in `ends`. Reserve the cell and both mouths with underscores. Keep a partner at the opposite corner of the field with both directions reversed. Validation follows every possible curve assuming all boxes have been removed and rejects loops. Rebuild models with `sculpt cue_hall`.

## Blue porcelain baths

On [bathhouse](../config/maps/bathhouse.toml), two jets mark the ends of each curtain. The stones are permanent. Break the cedar pails for a chance of an upgrade. Towel colors are decorative. The yellow duck marks a guaranteed drop. Walk through the water and shelter just behind it to avoid a blast across it, but watch for a charge kicked through the spray.

Rebuild the scenery with `sculpt bathhouse`. To remove this board, move the two `bathhouse.toml` files described below. Its exclusive models start with `bathhouse_` or `break_bathhouse_` and its music tracks are `bathhouse_battle` and `bathhouse_tense`.

## The type case

On [letterpress](../config/maps/letterpress.toml), the four tracks begin completely packed with type. Read the ivory `I` as a pillar and the tied `X` as a breakable bundle. A gilded `X` always holds a pickup. Clear the rows and columns to uncover a gold grid and make long kicks possible. The inlay has no effect on movement, blasts or damage.

The `letters` style uses a fused `O` for a charge. Watch the wick shorten. An ordinary charge turns from ivory to amber to red as the fuse runs down, even while stationary. Mint plus signs identify quick charges and harmless blasts. Red `!` stamps mark lethal cells. A floating `B`, `F` or `S` over a gold ring upgrades capacity, range or speed respectively.

Rebuild the scenery with `sculpt letterpress`. To remove this board, move the two `letterpress.toml` files described below. Its exclusive models start with `letterpress_` or `break_letterpress_` and its music tracks are `letterpress_battle` and `letterpress_tense`.

## Shadow theatre

On [shadow_theatre](../config/maps/shadow_theatre.toml), set a quick charge in the starting corner. The nearby panel blocks its flame. Watch the arrow at the foot of the panel. When the flame goes out, the exposed lane changes. Walk or kick through the lattice at any time. It dips to keep the crossing visible. The gold strip at its foot always marks the edge that stops fire. Brass-rimmed drums are permanent, lacquered cases break and lanterns guarantee a pickup.

Each `boards.features.screens` entry gives the adjacent `pillar`, diagonally opposite floor `at` and initial `dir` pointing from `at` across the panel. Reserve the three floor cells at that corner and provide a half-turn counterpart. No two stops may share an edge.

Rebuild the scenery with `sculpt shadow_theatre`. To remove this board, move the two `shadow_theatre.toml` files described below. Its exclusive models start with `shadow_theatre_` or `break_shadow_theatre_` and its music tracks are `shadow_theatre_battle` and `shadow_theatre_tense`.

## Low tide

Two cuts of water divide the [dockyard](../config/maps/dockyard.toml) into three crossings. Both banks connect all three bridges from the start. Use the open planks on rows 0 and 10 for a long kick, and step into the side pockets at columns 4 and 8 to get off its line. On the central bridge, lean against one of the four staggered mooring posts to throw across a short lane. The crates break and the gold buoys guarantee pickups. The moored tugs stay in the water.

Rebuild the scenery with `sculpt dockyard`. To remove this board, move the two `dockyard.toml` files described below. Its exclusive models start with `dockyard_` or `break_dockyard_` and its music tracks are `dockyard_battle` and `dockyard_tense`.

## Kite hill

Two white cords stretch across the [paper hill](../config/maps/kite_hill.toml) between columns 3 and 4 and between columns 8 and 9. Paper swallows mark both ends. Send a short fuse down either open lane near the start. It stops exactly where it can break a box beyond the cord. The first clearing also opens a capacity pickup inland. Later you can throw over a post beside a line to attack from both sides. Gold spools always reveal an upgrade.

Rebuild the scenery with `sculpt kite_hill`. To remove this board, move the two `kite_hill.toml` files described below. Its exclusive models start with `kite_hill_` or `break_kite_hill_` and its music tracks are `kite_hill_battle` and `kite_hill_tense`.

## After the rain

[Rooftops](../config/maps/rooftops.toml) offers a courtyard (11 by 9) and a long street (17 by 9, `--wide`). On either layout, walk two cells from your start toward the other side along the outer column. Rows 2 and 6 are clear all the way across. Kick from the near end or stand in the middle row at column 1 or the second column from the right and throw over a chimney onto either lane. The jars break. Golden lanterns always contain an upgrade. The two nearest starting lanterns in the courtyard guarantee extra capacity.

There are 44 and 68 breakable cells respectively, four ninths of the field. The pickup counts per half scale from the original board to 8 and 12. The open rows catch the last drops of rain. A charge placed there stays still until kicked. Watch for a wake as it rolls and a ripple where it stops.

Rebuild the scenery with `sculpt rooftops`. To remove this board, move the two `rooftops.toml` files described below. Its exclusive models start with `rooftops_` or `break_rooftops_` and its music tracks are `rooftops_battle` and `rooftops_tense`.

## Removing an optional board

For Mosaic, move `assets/themes/mosaic.toml` to hide the entry. Keep that theme for drawings that use the workshop. The mixed mechanisms in [shared.rs](../game/src/features/shared.rs) also have built-in models in a compiled game, so moving an older board out of an installation leaves its mechanisms available. If rebuilding from source, keep the listed shared models in the source tree.

Close the game, move the corresponding `config/maps/ID.toml` and `assets/themes/ID.toml` out of the installation and restart. Keep a copy to watch old replays. Code for an unused feature can stay in place. Only remove models and music exclusive to that board. Never remove the shared jungle files. The two sizes of a single board travel together.

For the post office, the exclusive models start with `post_office_` or `break_post_office_` in `assets/voxel`. The exclusive music names are `post_office_battle` and `post_office_tense`.

For the billiard room, remove the two `cue_hall.toml` files. The optional models start with `cue_hall_` or `break_cue_hall_`. Its exclusive music names are `cue_hall_battle` and `cue_hall_tense`.
