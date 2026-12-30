# Simulation rules

The authoritative entry point is [World::step](../core/src/lib.rs). All distances and timers use integers. One second contains 60 ticks. A cell measures 1,200 units and the top-left center is (600, 600). Coordinates increase right and down. The defaults are embedded from [rules.toml](../config/rules.toml). A file in the working directory overrides them.

## Field

[Map files](maps.md) set the size, symmetric terrain, box quota and distribution of upgrades. The following description is for the original jungle board.

The 13 by 11 interior has an impassable boundary and a pillar at every odd-column, odd-row intersection. The two starts are (0,0) and (12,10), with their two neighbors reserved. Starts rotate every round, including draws. A seeded shuffle selects 40 opposite pairs of boxes. Two pairs within columns 4 through 8 and rows 3 through 7 are special. A fifth special box occupies (6,5).

Each row-major half excluding the center gets four capacity, four range and three speed upgrades, shuffled independently. Special boxes are filled first. The center gets a separate random upgrade. Players collect in the cell of their center. Simultaneous collectors all gain the upgrade. Even a capped player consumes it.

## Falling eggs

All boards offer a neutral delivery at 40 seconds and then every 8 to 12 whole seconds. A separate seeded stream picks locations, intervals and contents. It leaves the starting boxes and their contents unchanged. Disable deliveries with `eggs = false` in [rules.toml](../config/rules.toml) or `bomber-runner --eggs off`. Replays remember the switch. Older recordings without it always use the original rules.

Three seconds before impact, a marker shows the landing cell. Select it in the following order.

1. Consider only floor cells. Exclude pickups, grounded charges, map mechanisms, announced landing cells of eggs and airborne charges, and cells that will grow thorns before impact.
2. Measure the shortest walking distances, treating solid tiles and grounded charges as obstacles. If both players can reach any common cell, keep only cells reachable by both. If their paths are completely disconnected, use Manhattan distances instead and allow cells in any region.
3. Choose uniformly among remaining cells at least three steps from both players whose distances differ by at most two. When none qualify, waive both numeric limits and choose the smallest distance difference, breaking ties randomly. Skip this delivery if no cells survived the first two steps.

The egg cracks after charges land and before pickup collection. A player on the target immediately collects the upgrade. If both are there, both collect it. The egg cannot hurt or displace a player or move a charge. An existing flame fries it. A now-solid cell wastes it. A charge parked there after the warning can sit over the upgrade and burn it when it explodes.

At impact, choose uniformly among capacity, range and speed upgrades that at least one player can still use. If both players reach every cap, deliveries stop. A death or the end of the round cancels pending deliveries.

## Movement and turning

A player starts at 80 units per tick, gains 16 per speed upgrade and can take three increases. Players can overlap. The center decides which cell a player occupies, and a center never rests exactly on a cell border.

The newest held direction has priority. If its way is blocked, the second held direction applies. If the newest direction is blocked by anything other than a pillar, the second one may also push against a pillar. The second direction is ignored when it is the opposite of the first, and while a charge that was just kicked is still rolling out of the next cell.

A turn combines forward movement and lateral correction within one speed budget. Facing a pillar, a player slides to the nearer junction and turns there when any of these holds:

- The offset from the pillar's axis is at least `turn_percent` of a cell (35).
- The player is running and the junction ahead is within `lookahead` ticks of travel (9).
- The player is running and passed the junction no more than `lookbehind` ticks of travel ago (7).

A player still counts as running for `coast` ticks (4) after coming to a halt, so releasing one key shortly before pressing the next makes no difference. In every other case the player squares up with the pillar and pushes against it. An early press only counts while it is held.

## Charges

One press requests one charge in the current cell, before movement. A failed request is retried for `buffer` more ticks (6). Concurrent requests from one cell cancel. Capacity starts at one and caps at six. Range starts at two and caps at eight. The first four charges per player per round have a 60-tick fuse and harmless fire. Later charges use 150 ticks by default, with 120 and 180 also selectable. A player standing on a charge can leave its cell but not return.

**Kicking.** From the adjacent center, walking toward a resting charge kicks it if the cell beyond is free of obstacles, charges and players. A player holding a second direction still goes to the center and kicks. Conflicting directions cancel. The charge slides at 176 units per tick. It stops at the center before an obstacle, another charge or a player. If the way closes after it has passed the center, it rolls back to that center at the same speed. Two charges entering the same cell in the same tick both roll back. It crosses pickups and detonates on entering fire. The slide speed must never place a charge exactly on a cell border, because such a charge would behave differently by direction. The rules loader rejects such values.

**Throwing.** Press while pushing against a pillar to throw over it. A press while still squaring up waits for the center, and other directions have no effect for those few ticks. If the throw is impossible at the press or at the center, the charge is dropped at the feet. The request ends when the player leaves the pillar or when the buffer runs out, so a running player never throws. The first flight travels two cells in 24 ticks. A charge occupying the landing cell forces another two-cell hop in 18 ticks. The landing cell is checked again upon arrival, including simultaneous arrivals. A charge that can neither land nor hop on explodes there. Flight ignores occupancy and fire en route. The fuse keeps running, and an expired airborne charge explodes upon landing. Landing on fire detonates immediately. A player under the landing can leave.

**Grooves.** A sliding charge entering a groove through one of its marked sides exits through the other. The turn happens at the exact center and retains the unused movement for that tick. A closed exit stops the charge at the center. A kick from rest in the groove tests the same exit. Charges arriving from unmarked sides continue straight. A throw can land and stay in the groove. Walking and flames ignore it.

**Water curtains.** Stop a blast just before it crosses the curtain, from either side. This also protects boxes, pickups and other charges across the gap. An arm running along the water keeps its full range. Players and sliding or airborne charges cross freely.

**Type tracks.** Each track is a row or column of ordinary boxes. After a box burns away, its cell opens as usual. A gold line marks the cleared route. The normal slide, kick, throw and fire rules still apply. A red `!` takes precedence over a harmless `+` when the two fires overlap.

**Hinged panels.** Each screen blocks a single gap in both directions. Players, kicks and throws pass through. A blocked ray, even from a quick charge, starts the preview. The screen stays in place through the last hot tick of every ray that reached it. Simultaneous or overlapping contacts produce just one quarter turn when that interval ends. The first tick after the turn uses the new gap.

**Water.** A water cell behaves like the outside wall. It stops walking, kicks and flames at the last dry cell. A player cannot lean against it to throw. If a throw over a post would land in the water, the usual failed throw rule applies. A later bounce must also have a dry landing. Thorns, hidden loot and falling eggs skip water. Passing a boat has no effect.

**Kite lines.** A rolling charge stops at the center of the cell before the cord, in either direction. A charge resting there cannot be kicked across that edge. It can still be kicked along the line or away from it. Walking, blasts and airborne travel including bounces ignore the cord. A catch neither lights a fuse nor changes its duration.

**Wet roofs.** Both sizes of `rooftops` have two clear lanes. A chimney is a normal pillar. Puddles and spray are visual effects. Movement speed, blast range, fuse length and throwing distance stay the same on wet and dry cells. The ordinary default board remains the 13 by 11 jungle.

**Mosaic.** A [seeded drawing](maps.md#mosaic-workshop) can mix a sorting lane, a bend, a curtain, type tracks, a hinged panel, a kite cord and the four mechanisms below. Terrain and stamps have half-turn symmetry. Wind is a single current across the board. The drawing fixes the crate positions before the round. Pickup shuffles and the delivery clock still use the gameplay seed. Walking crosses every seam. A roll chooses its direction in the current groove before checking the outgoing edge for a cord. Fire tests both curtains and the current positions of the panels.

### Workshop mechanisms

- **Cheese.** A solid yellow crate stops feet and rolling charges. A flame breaks it and continues with its remaining range. Other flames can still pass through while the crate burns.
- **One-sided crate.** The arrow points at the only side that admits fire. A flame from that side breaks the crate and stops there. A flame from any other side stops short. Simultaneous rays see the same intact crate.
- **Sea breeze.** Every eight seconds a gust moves players and grounded charges one cell in the indicated direction. A warning sounds one second ahead. The dials then reverse for the next gust. A contiguous line moves together if there is room at the front. A thrown charge follows its flight. A charge blown into fire explodes immediately.
- **Movable spikes.** Hold a direction against the post for 24 ticks once centered. Releasing resets the timer. The post needs a free landing cell clear of other mechanisms, pickups, flames and pending deliveries. Simultaneous claims on the same destination cancel. A spiked post cannot support a throw. A rolling charge explodes in the last cell before the spikes on contact, even on the initial kick. A cord on the outgoing edge catches the roll first.

## Fire and round resolution

All charges due together trace full crosses against the same map. Walls, pillars and thorns exclude their cells. Boxes, exposed upgrades and grounded charges include their cell and stop the ray. An exposed upgrade burns. An ignited charge has at most three ticks left. Fire lasts 18 ticks including ignition. A burning box stays solid and reveals its contents after the last overlapping fire expires. Any ordinary fire kills at the center cell, including the owner's. Quick fire can start a lethal chain.

In a classic round, a death stops new placements. Untriggered charges disappear, including airborne ones. Triggered charges and existing fire resolve. Wait at least 30 more ticks and until all fire expires. No survivors means a draw. Time expiry with opponents still alive is also a draw. Draws award no point. The default round lasts three minutes and the default target is three wins. Available durations are one, two, three, five minutes or unlimited. Win targets range from one to five.

Optional shrinking is off by default and requires a finite clock. With 60, 45, 30 and 15 seconds left, each successive ring grows clockwise from the upper left and lower right. Each pair takes 16 ticks. Pillars are skipped. A warning appears up to 60 ticks before growth. Growth kills occupants and removes boxes, pickups and grounded charges. The last open region is five by three. Each axis stops closing when it reaches that size. Extra columns or rows keep closing at the same cadence during the final wave.

Each tick applies growth, placement or throwing, movement and kicks, wind, spike pushes, sliding and landing, falling eggs, pickup collection, fuses and explosions, deaths, cooling, then victory. For event details see [the display interface](display.md). The display forecast assumes no more inputs and ignores concealed drops.

## Objective rounds

The [two dedicated boards](maps.md#objective-boards) have a three-minute clock, fixed boundaries and no falling eggs. A knockout leaves charges in play. The player keeps upgrades and returns after three seconds, at the starting corner or the nearest vacant floor clear of fire and charges. A ring marks 1.5 seconds of protection. Forfeits still end play immediately.

### Treasure

Collect 22 points to win. A stone has one, two or three dots and grants that many points. The opening has three mirrored pairs and a three-point stone in the center. A box without an upgrade may hold another stone. Every six seconds a wave can place a matched pair or replenish the center while fewer than eight stones remain on the board.

Gems let players, charges and fire pass. A knockout scatters the entire score in stones near the hit. They land 18 ticks later. Collect after fire resolves for the tick. If both players are on a stone, the one closer to its center in walking distance takes it. An exact tie leaves it there. If both reach the target together, the higher total wins. More points also win at time expiry. Equal final scores draw.

### Sweep

Each bank starts with five beetles. The river stops players, fire, sliding charges, throws and bounces. A beetle shares a cell harmlessly with a player. It points toward its next hop. A charge can block the landing. Either kind of fire clears the beetle, even if several blasts reach it together.

The first player to empty their bank wins. Check both banks together after all hits on a tick and before sending reinforcements. A simultaneous clear draws. While play continues, each hit sends one beetle to the opposite bank. It counts there immediately. Its landing ring lasts 36 ticks, longer if fire or a charge occupies the destination. It becomes vulnerable on the step after landing. At time expiry the player with fewer beetles wins, with a draw for equal counts.

## Reproducibility

The same rules, seed, spawn rotation and inputs always give the same round, including its events. [Rules::digest](../core/src/lib.rs) identifies all settings that influence a round. Opposite corners are exact mirror images. A single neutral delivery can break the symmetry of a mirrored round.
