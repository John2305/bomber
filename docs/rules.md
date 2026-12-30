# Simulation rules

The authoritative entry point is [World::step](../core/src/lib.rs). All distances and timers use integers. One second contains 60 ticks. A cell measures 1,200 units and the top-left center is (600, 600). Coordinates increase right and down. The defaults are embedded from [rules.toml](../config/rules.toml). A file in the working directory overrides them.

## Field

[Map files](maps.md) set the size, symmetric terrain, box quota and distribution of upgrades. The following description is for the original jungle board.

The 13 by 11 interior has an impassable boundary and a pillar at every odd-column, odd-row intersection. The two starts are (0,0) and (12,10), with their two neighbors reserved. Starts rotate every round, including draws. Classic places 40 opposite pairs of boxes and one extra box at (6,5).

Look for 19 marked boxes in either mode. Thirteen sit in columns 3 through 9 and rows 2 through 8. The rest lie farther out, including two on the opening routes from each corner. Each marked box holds an upgrade. On opposite opening routes the prizes match. Each half gets four capacity, four range and three speed upgrades, leaving only two for ordinary boxes. The center gets a separate random upgrade.

Players collect in the cell of their center. Simultaneous collectors all gain the upgrade. Even a capped player consumes it. You can kick or throw a charge to burn a rival's exposed upgrade before they reach it.

## Falling eggs

All boards offer a neutral delivery at 40 seconds and then every 8 to 12 whole seconds. A separate seeded stream picks locations, intervals and contents. It leaves the starting boxes and their contents unchanged. Disable deliveries with `eggs = false` in [rules.toml](../config/rules.toml) or `bomber-runner --eggs off`. Replays remember the switch. Older recordings without it always use the original rules.

Three seconds before impact, a marker shows the landing cell. Select it in the following order.

1. Consider only floor cells. Exclude pickups, grounded charges, map mechanisms, announced landing cells of eggs and airborne charges, and cells that will grow thorns before impact.
2. Measure the shortest walking distances, treating solid tiles and grounded charges as obstacles. If both players can reach any common cell, keep only cells reachable by both. If their paths are completely disconnected, use Manhattan distances instead and allow cells in any region.
3. Choose uniformly among remaining cells at least three steps from both players whose distances differ by at most two. When none qualify, waive both numeric limits and choose the smallest distance difference, breaking ties randomly. Skip this delivery if no cells survived the first two steps.

The egg cracks after charges land and before pickup collection. A player on the target immediately collects the upgrade. If both are there, both collect it. The egg cannot hurt or displace a player or move a charge. An existing flame fries it. A now-solid cell wastes it. A charge parked there after the warning can sit over the upgrade and burn it when it explodes.

At impact, choose uniformly among capacity, range and speed upgrades that at least one player can still use. If both players reach every cap, deliveries stop. A knockout in Classic or the end of a round cancels pending deliveries. In Deathmatch a pending delivery still lands while a player is down. New targets require both players on the board.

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

**Grooves.** A sliding charge entering a groove through one of its marked sides exits through the other. The turn happens at the exact center and retains the unused movement for that tick. A closed exit stops the charge at the center. A kick from rest in the groove tests the same exit. Charges arriving from unmarked sides continue straight. A throw can land and stay in the groove. A gust can also leave a resting charge there. Kick from one marked side to send it out through the other. Walking and flames ignore it.

**Prisms.** A prism occupies a pillar cell and has a point on every face. Walking into it is harmless. It stays fixed and cannot support throws. A rolling charge that reaches a point explodes in the adjacent cell. Kicking a charge already against the point triggers it in place. A cord across the outgoing edge stops a roll before it strikes the prism. Other faces stay live. If the cell where the impact happens is under active spray, the charge fizzles there.

**Spray.** Jets start with four dry seconds. A warning marks the next group one and a half seconds before the water arrives. That group stays wet for six seconds, with a one-second fade at the end. A four-second dry gap follows before the next group starts. Groups cycle in order. Marked cells stay clear of boxes, upgrades and falling eggs.

An active jet removes existing fire on its cell. Incoming rays stop just short. A charge whose fuse expires there makes no fire and frees its owner's slot. Kicks, throws, wind and walking work normally. Fuses continue counting down. Once the cell dries, a surviving charge can explode normally and previously blocked fire stays out.

**Water.** A water cell behaves like the outside wall. It stops walking, kicks and flames at the last dry cell. A player cannot lean against it to throw. If a throw over a post would land in the water, the usual failed throw rule applies. A later bounce must also have a dry landing. Thorns, hidden loot and falling eggs skip water. Passing a boat has no effect.

**Kite lines.** A rolling charge stops at the center of the cell before the cord, in either direction. A charge resting there cannot be kicked across that edge. It can still be kicked along the line or away from it. Walking, blasts and airborne travel including bounces ignore the cord. A catch neither lights a fuse nor changes its duration.

**Wind.** A one-second warning precedes each gust. Every eight seconds a gust moves players and grounded charges one cell in the indicated direction. The dials then reverse. A contiguous line moves together if there is room at the front. Airborne charges follow their flights. Wind can carry a charge across a cord. Blowing a charge into fire or against a prism detonates it immediately, subject to spray at the detonation cell.

**Layouts.** Type tracks are straight runs of breakable boxes. Look for the gold marks along them. A cleared track follows normal walking and blast rules. Both rooftop sizes have two clear lanes and ordinary chimney pillars. A [seeded drawing](maps.md#mosaic-workshop) fixes the crate positions before the round. The gameplay seed selects marked crates, pickups and deliveries.

## Fire and round resolution

All charges due together trace full crosses against the same map. Walls, pillars and thorns exclude their cells. Boxes, exposed upgrades and grounded charges include their cell and stop the ray. An exposed upgrade burns. An ignited charge has at most three ticks left. Fire lasts 18 ticks including ignition. A burning box stays solid and reveals its contents after the last overlapping fire expires. Any ordinary fire kills at the center cell, including the owner's. Quick fire can start a lethal chain.

In a classic round, a death stops new placements. Untriggered charges disappear, including airborne ones. Triggered charges and existing fire resolve. Wait at least 30 more ticks and until all fire expires. No survivors means a draw. Time expiry with opponents still alive is also a draw. Draws award no point. The default round lasts three minutes and the default target is three wins. Available durations are one, two, three, five minutes or unlimited. Win targets range from one to five.

Optional shrinking is off by default and requires a finite clock. With 60, 45, 30 and 15 seconds left, each successive ring grows clockwise from the upper left and lower right. Each pair takes 16 ticks. Pillars are skipped. A warning appears up to 60 ticks before growth. Growth kills occupants and removes boxes, pickups and grounded charges. The last open region is five by three. Each axis stops closing when it reaches that size. Extra columns or rows keep closing at the same cadence during the final wave.

Each tick applies growth, spray changes, returns, placement or throwing, movement and kicks, wind, slides and landings, falling eggs, pickups, fuses and explosions, deaths, Deathmatch scoring, cooling and victory. The display forecast assumes no more inputs and ignores concealed drops. See [display events](display.md).

## Deathmatch

Deathmatch lasts one round on any map. Choose two, three or five minutes. The default is three. Shrinking stays off and the falling egg setting carries over. Dense maps have a limit of 60 boxes in opposite pairs, plus any center egg. Fixed drawings, guaranteed boxes and the full upgrade supply take precedence over that limit.

Every knockout awards the opponent one point, including self-inflicted deaths. A simultaneous trade gives one to each side. The longest streak counts opponents knocked out by the player, excluding points awarded for enemy self-destruction. Resolve both attacks before ending either streak. Forfeits end play directly.

A downed player returns after two seconds to the starting corner farther from the surviving opponent. Ties and simultaneous returns prefer the original spawn. If the cell is occupied, on fire or reserved for a landing, choose the nearest clear alternative. Retry if no cell is available. A shield covers the first 90 ticks back. Successfully placing, kicking or throwing a charge breaks it immediately. Players retain upgrades and their remaining quick charges. Existing charges keep their fuse and ownership. Broken boxes stay broken.

At the buzzer the higher score wins. A tie extends the same board for up to one minute. The first lead wins. Equal trades keep overtime running. A tie at the end is a draw.

## Reproducibility

Rules, seed, spawn rotation and inputs determine the round and its events. [Rules::digest](../core/src/lib.rs) includes the effective opening quota. Terrain has half-turn symmetry. A single neutral delivery can break the symmetry of a mirrored round.

Watch older recordings of either Jungle skin, Letterpress and the small rooftop courtyard in v2.0.0. For every other board, including the long rooftop street and workshop drawings, use v2.0.0 for recordings made in that release and v1.1.0 for earlier ones. Keep the original filenames and files intact. The player checks the opening revision before starting a replay.
