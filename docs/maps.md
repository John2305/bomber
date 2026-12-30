# Boards

Start at [jungle.toml](../config/maps/jungle.toml). A map has one file in `config/maps`, a matching theme in `assets/themes` and a stable lowercase identifier made of letters, digits and underscores. Both jungle styles share the original board. The simulation embeds that board as a fallback.

From the game directory, run `bomber-runner --map jungle --seed 1 --rounds 2` with Basic installed. Each round changes starting corners. Add `--wide` for a second layout when available. Use `bomber-runner --verify PATH` to restore a replay. Additional boards store tapes under their map ID (with a `_wide` suffix for a second layout) and include the ID in the JSON. Keep the original filename, which encodes rotation, time, fuse and shrinking. The checksum includes board data. Replaying requires the same board.

## Classic and Deathmatch

Both modes use the same board list. In [Deathmatch](rules.md#deathmatch) the opening is capped at 60 boxes in pairs where the layout permits it. Fixed placements, the extra center egg and pickup counts are preserved. The command-line switch remains `--duel`.

```text
bomber-runner --map jungle --duel --minutes 3 --matches 2
bomber-runner --map rooftops --wide --rounds 20 --seed 1
```

With `--matches`, `match_wins` and `match_draws` count completed matches. With `--rounds` those two fields stay zero because a batch may end mid-match. In both cases `knocked_out` counts deaths other than self-inflicted ones by victim seat and `self_kills` counts self-inflicted deaths. `corner_wins` follows the starting corners even when seats rotate. `overtime` counts rounds that entered extra time.

`contact_rounds` counts each mechanism at most once per round. A groove must turn a charge, a line must catch one and a prism must detonate one. Spray counts when it suppresses an explosion, cuts a ray or clears existing fire. Wind must move a player or a charge or force a prism impact. `wind_over_line` and `wind_into_prism` count those specific interactions. Empty cycles and warnings do not count.

## Mosaic workshop

Pick `mosaic` for a generated board. The random card picks an installed board instead. Steel dies and blue pools block walking. All wooden cases break the same way. A gold flower always holds a pickup.

The generator chooses 11 by 9, 13 by 11 or 17 by 9. Each seed has a one-in-three chance of a plain layout. Otherwise it picks one of seven pairs with equal probability. Bends go with prisms, spray or wind. Wind can also go with prisms or cords. The two remaining pairs are spray with prisms and cords with prisms. Only boards with cords and prisms replace some pillars with water.

Clear the boxes to open at least two straight runs for long kicks. Each stamp has a half-turn partner. Both starting corners must have room to turn and every playable cell needs a path back to the first corner after the crates are gone. [Density ranges](../config/mosaic.toml) are percentages of the whole field. Required pieces and reserved floor take priority. A layout seed fixes the terrain and crates for a given generator version.

Run `bomber-runner --map mosaic --seed 36001 --rounds 400 --layout-rounds 10 --out replays` to test forty fields ten times each. For zero-based round i, the gameplay seed is 36001 + i, the rotation is i modulo 2 and the layout seed is 36001 + floor(i / 10). Omitting `--layout-rounds` uses the gameplay seed for both. Pickups remain hidden. Replays under `replays/mosaic` carry the public drawing and validate it before playback.

For a host, call `rules.select_map("mosaic", false)?` for a preview. Call `rules.prepare_round(seed)?` before building the world, starting the drivers and opening a recording. Other map choices are left intact. Use `sculpt mosaic` to rebuild the workshop models.

## Drawing a board

Pick a stamp on the left, then click the grid. A gold outline marks the cursor and a mint outline marks the opposite cell. Both exits at each starting corner must stay clear. A red **!** marks a blocked start, a corner without a safe turn, a cut-off tile or a conflicting stamp. Both players must be able to meet and reach every box without relying on a lucky drop.

| Task | Keyboard | Pointer |
| --- | --- | --- |
| Move, draw, erase | Arrows or WASD, Space, Delete | Click to draw, right-click to erase |
| Switch stamp, turn clockwise | Q / E, R | Choose a stamp, then Turn |
| Choose a spray group | R with Spray selected | Click a numbered group |
| Undo, redo | Z / Y | Undo, Redo |
| Start a blank board of the next size | Tab | Size |
| Save a new file, open a drawing | F5, F9 | Save, Open |
| Try the current drawing, go back | Enter, Escape | Try it, Back |

On a controller use the directional pad or left stick to move, A to draw, X to erase and Y to turn. The bumpers choose a stamp and the triggers undo and redo. Hold Back and tap A for size, X to save or Y to open. Start a playtest with Start. Use B to return. In the file list, move vertically between drawings, horizontally between pages and press A to open.

Use the eraser, pillar, box and pool to draw terrain. A center box guarantees a pickup. Keep pools to at most one eighth of the field. A bend connects the selected side to the next side clockwise. Both wind markers point in the same direction. Place up to six prisms at least three steps from either start. Mark a cord on an edge to catch a rolling charge or protect one face of a prism. Use cords with another mechanism.

Choose Spray and paint a pair of clear floor cells. Press R or controller Y to start the next group. Each group holds one pair on 11 × 9 and up to two pairs on the larger boards. Dots under the group numbers show how many pairs are in use. Complete two or three groups before testing or saving. The jets spray each group in order, with four dry seconds before each six-second shower.

A bend can lead straight onto a spray cell or into a prism. Add the target and track in either order. Erase the target to keep the bend or erase the bend itself to keep the target. Erasing the last pair in a spray group closes the gap in the numbering. Undo also restores the drawing after changing size or opening a file.

The workshop converts older drawings in memory and shows a notice. Former special brick cells become ordinary boxes and movable posts become fixed prisms. Obsolete edge and counter markings disappear. The source file stays intact. If only cords remain, the drawing still opens for editing. Add a second mechanism or erase the cords before testing or saving. Save to a new file to keep the converted drawing.

Saving creates a single file such as `maps/sketch_0001.toml` alongside the game, using the next free number. Send that file to another player. They can put it under `maps/` and restart the game to play it, or open it in the workshop to edit it. To remove the board, move the file out of `maps/`. Keep the Mosaic theme installed. Replays already contain the drawing.

Use a filename with 1 to 48 lowercase ASCII letters, digits and underscores before `.toml`. Avoid device names and the reserved ending `_wide`. For example, `maps/river.toml` appears to bots as `custom_river`. Try `bomber-runner --map custom_river --rounds 2` to play from both corners. Malformed, linked or oversized files (over 64 KiB) are skipped. A drawing contains only `layout` and optional `features`, with fixed tiles and one of the three Mosaic sizes. The game supplies the theme, rules and hidden contents.

## Workshop collection

These four boards have their own cards. Inlays on wooden lids are decorative.

| Board | Field | Opening idea |
| --- | --- | --- |
| [Paper Pinwheel](../config/maps/pinwheel.toml) | 11 × 9 | Let the first gust carry a charge from (2,2) onto the blade at (3,2). Kick right to send it down. |
| [Cloud Steps](../config/maps/cloudstep.toml) | 13 × 11 | Watch three spray groups take turns in front of the prisms. A hit on a wet approach fizzles. |
| [Shuttle Bridge](../config/maps/shuttle.toml) | 17 × 9 | A cord protects the left face of the prism at (5,4). Roll into its right face to detonate. |
| [Windsock Square](../config/maps/windsock.toml) | 11 × 9 | Leave a charge at (2,3) just before the first gust. It strikes the point at (3,3). |

To edit one, copy its `layout` and feature tables into a new drawing in `maps/`. Leave out the theme, board header, box count, egg settings and drop counts. Rename `boards.features` to `features` in each table heading. Open the drawing in the workshop.

To remove one card, move the matching file out of `config/maps/` and the same-named theme out of `assets/themes/`. Keep both to restore older replays. The first three finishes use `atelier_rose_`, `atelier_jade_` and `atelier_ink_` respectively, including their `break_` models. Keep the shared `mosaic_` models. Run `sculpt atelier` to rebuild all three finishes.

### Windsock Square

Use `#` for prism cells and `_` for both wind anchors. The [board file](../config/maps/windsock.toml) shows four prisms and a horizontal current that reverses every eight seconds. Rebuild wind markers with `sculpt switches`.

## File format

The theme name precedes one or two `[[boards]]` tables. The first is the default. Width and height come from `layout`, an array of equal-length ASCII rows. Use odd dimensions and half-turn symmetry. Keep the top-left corner and its two neighbors clear, and likewise for the opposite corner.

| Symbol | At generation |
| --- | --- |
| `_` | Always open |
| `.` | Candidate for a random box |
| `#` | Pillar |
| `~` | Water, a permanent wall inside the field |
| `+` | Fixed box that can receive a guaranteed marker |
| `G` | A guaranteed starting box drawn from the half's capacity quota |
| `E` | Extra guaranteed box at the center, which can also be left open with `_` |

`boxes` counts both halves together, including fixed boxes and marked pairs but excluding the center. Coordinates start at (0,0) at top left and increase right and down. The first half is all cells before the center in row-major order.

`egg_pairs` sets a target for marked pairs, including any `G` pairs. The deal looks for two prizes three to six steps from each start and places roughly two thirds of the markers in the inclusive `egg_zone` rectangle [left, top, right, bottom]. At least a third of the playable cells there remain unmarked. Mirrored sites avoid spray, prism and wind markers, the mouths of bends and both sides of cords. Workshop drawings use only existing crates, so a sparse drawing may offer fewer marked pairs. A gameplay seed can change which crates are marked on the same drawing.

Each half has a shuffled bag of `per_half` pickups in the order of `drops` in [rules.toml](../config/rules.toml). In the default order, [4, 4, 3] gives four capacity, four range and three speed upgrades. Marked boxes receive upgrades first. The contents of marked pairs within six steps of the starts match. The remaining upgrades go into ordinary crates. The live grid identifies guaranteed boxes with `E` and keeps the contents hidden.

## Night shift

On [Night Shift](../config/maps/post_office.toml), staggered pillar rows break up vertical runs. Clear a full horizontal lane for a long kick. A parcel two cells inward on both axes from either starting corner guarantees a capacity upgrade.

To rebuild the scenery from source, run `cargo build -p bomber-runner --example sculpt`, then run the resulting `sculpt post_office` from the game directory. This replaces the matching models, including their fracture pieces. [The model format](../assets/voxel/README.md) also allows hand editing.

## Crescent billiards

On [cue_hall](../config/maps/cue_hall.toml), go two cells down from the first corner, move right one cell and leave a charge. Step back left and kick right. The stripe bends the charge down at (2,2), then right at (2,6). It strikes the prism at (4,6) and explodes at (3,6). Reverse both directions from the far corner. To leave a charge in the first groove, stand two cells right of the first corner and throw down over the cushion.

Each entry in `boards.features.grooves` has a floor coordinate `at` and two adjacent sides in `ends`. Reserve the bend and its open mouths with underscores. An outlet that ends directly at a prism uses `#` for the prism. Keep a partner at the opposite corner of the field with both directions reversed. Validation follows every possible curve assuming all boxes have been removed and rejects loops. Rebuild models with `sculpt cue_hall`.

## Blue porcelain baths

On [Blue Porcelain Baths](../config/maps/bathhouse.toml), two groups of cells take turns receiving spray. Kick right into the drain at (2,2) to park a charge on the outlet at (2,3). That outlet and (10,7) get wet first. The next shower covers (3,4) and (9,6). A four-second dry interval separates six-second showers. The [board file](../config/maps/bathhouse.toml) lists groups in order and specifies the timing in ticks. Keep each target on clear floor. The [bot protocol](bot-protocol.md#map-details) describes the warnings and exact transition step.

Rebuild the scenery with `sculpt bathhouse`. To remove this board, move the two `bathhouse.toml` files described below. Its exclusive models start with `bathhouse_` or `break_bathhouse_` and its music tracks are `bathhouse_battle` and `bathhouse_tense`.

## The type case

On [letterpress](../config/maps/letterpress.toml), the four tracks begin completely packed with type. Read the ivory `I` as a pillar and the tied `X` as a breakable bundle. A gilded `X` always holds a pickup. The first bundle three steps along each starting edge, at (3,0) or (9,10), gives extra capacity. Clear the rows and columns to uncover a gold grid and make long kicks possible. The inlay has no effect on movement, blasts or damage.

The `letters` style uses a fused `O` for a charge. Watch the wick shorten. An ordinary charge turns from ivory to amber to red as the fuse runs down, even while stationary. Mint plus signs identify quick charges and harmless blasts. Red `!` stamps mark lethal cells. A floating `B`, `F` or `S` over a gold ring upgrades capacity, range or speed respectively.

Rebuild the scenery with `sculpt letterpress`. To remove this board, move the two `letterpress.toml` files described below. Its exclusive models start with `letterpress_` or `break_letterpress_` and its music tracks are `letterpress_battle` and `letterpress_tense`.

## Shadow theatre

On [Shadow Theatre](../config/maps/shadow_theatre.toml), two galleries wrap around a central stage. Use the four openings to approach from a different side. The backlit puppets stay outside the field.

Rebuild the scenery with `sculpt shadow_theatre`. To remove this board, move the two `shadow_theatre.toml` files described below. Its exclusive models start with `shadow_theatre_` or `break_shadow_theatre_` and its music tracks are `shadow_theatre_battle` and `shadow_theatre_tense`.

## Low tide

Four inlets occupy sixteen cells on [Low Tide](../config/maps/dockyard.toml). Three straight bridges on columns 2, 6 and 10 connect the upper and lower sections. Each side bridge has a crate at either end. Break the central buoy to open the middle bridge, or use the outer walks for a long kick. Gold buoys always hold upgrades.

Rebuild the scenery with `sculpt dockyard`. To remove this board, move the two `dockyard.toml` files described below. Its exclusive models start with `dockyard_` or `break_dockyard_` and its music tracks are `dockyard_battle` and `dockyard_tense`.

## Kite hill

Two white cords stretch across [Kite Hill](../config/maps/kite_hill.toml) between columns 3 and 4 and between columns 8 and 9. Roll a charge along the top row toward the first cord. The charge stops in column 3. An eastward gust carries it to column 4 if the way is clear. Paper swallows mark the ends. Gold spools always reveal an upgrade. The two starting spools at (5,0) and (7,10) guarantee extra capacity. Aim a starter charge down either opening lane to reach a marked spool beyond the cord.

Rebuild the scenery with `sculpt kite_hill`. To remove this board, move the two `kite_hill.toml` files described below. Its exclusive models start with `kite_hill_` or `break_kite_hill_` and its music tracks are `kite_hill_battle` and `kite_hill_tense`.

## After the rain

[Rooftops](../config/maps/rooftops.toml) offers a courtyard (11 by 9) and a long street (17 by 9, `--wide`). Rows 2 and 6 are clear across the field. The courtyard uses isolated chimneys. The street also has runs of two or three. A player on the middle row can throw onto either lane over a chimney at column 1 or the second column from the right.

The layouts have 44 and 56 breakable cells. Their pickup counts per half are 8 and 12. Golden lanterns always hold an upgrade. The two nearest starting lanterns in the courtyard guarantee extra capacity.

Rebuild the scenery with `sculpt rooftops`. To remove this board, move the two `rooftops.toml` files described below. Its exclusive models start with `rooftops_` or `break_rooftops_` and its music tracks are `rooftops_battle` and `rooftops_tense`.

## Removing an optional board

For Mosaic, move `assets/themes/mosaic.toml` to hide the entry. Keep that theme for drawings that use the workshop. The mixed mechanisms in [shared.rs](../game/src/features/shared.rs) also have built-in models in a compiled game, so moving an older board out of an installation leaves its mechanisms available. If rebuilding from source, keep the listed shared models in the source tree.

Close the game, move the corresponding `config/maps/ID.toml` and `assets/themes/ID.toml` out of the installation and restart. Keep a copy to watch recordings of that version. Only remove models and music exclusive to the board. Keep the shared Jungle files. The two rooftop sizes travel together. The [replay rules](rules.md) explain which release can play an earlier opening.

For the post office, the exclusive models start with `post_office_` or `break_post_office_` in `assets/voxel`. The exclusive music names are `post_office_battle` and `post_office_tense`.

For the billiard room, remove the two `cue_hall.toml` files. The optional models start with `cue_hall_` or `break_cue_hall_`. Its exclusive music names are `cue_hall_battle` and `cue_hall_tense`.
