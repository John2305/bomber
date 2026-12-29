# Boards

Start at [jungle.toml](../config/maps/jungle.toml). A map has one file in `config/maps`, a matching theme in `assets/themes` and a stable lowercase identifier made of letters, digits and underscores. Both jungle styles share the original board. The simulation embeds that board as a fallback.

From the game directory, run `bomber-runner --map jungle --seed 1 --rounds 2` with Basic installed. Each round changes starting corners. Add `--wide` for a second layout when available. Use `bomber-runner --verify PATH` to restore a replay. Additional boards store tapes under their map ID (with a `_wide` suffix for a second layout) and include the ID in the JSON. Keep the original filename, which encodes rotation, time, fuse and shrinking. The checksum includes board data. Replaying requires the same board.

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

Close the game, move the corresponding `config/maps/ID.toml` and `assets/themes/ID.toml` out of the installation and restart. Keep a copy to watch old replays. Code for an unused feature can stay in place. Only remove models and music exclusive to that board. Never remove the shared jungle files. The two sizes of a single board travel together.

For the post office, the exclusive models start with `post_office_` or `break_post_office_` in `assets/voxel`. The exclusive music names are `post_office_battle` and `post_office_tense`.

For the billiard room, remove the two `cue_hall.toml` files. The optional models start with `cue_hall_` or `break_cue_hall_`. Its exclusive music names are `cue_hall_battle` and `cue_hall_tense`.
