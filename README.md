**English** | [简体中文](README.zh.md) | [日本語](README.ja.md)

# BOMBER

A bomb duel for two on one PC, played on a small jungle board: two fighters built from little cubes in a round and
solid world. Play against a friend at the same keyboard, against a computer player, or lean back and let two computer
players fight.

![A round in the jungle](docs/images/play.jpg)

What makes it its own game:

- **Everybody kicks from the start.** Walk into a bomb and it rolls away until something stops it. The other player can
  kick it straight back.
- **Bombs fly over pillars.** Push against a pillar, press the bomb key, and the bomb lands on the other side. If a bomb
  already lies there, it bounces on to the next place.
- **No slow opening.** The first four bombs of each player are seed pods. They burst after one second, clear boxes and
  hurt nobody.
- **The opening is a race.** Ordinary boxes hardly ever hold anything. About twenty painted eggs always do: most of them stand
  together in the middle, a few near the edges, two of them close to your corner. You have three seconds to look at the board and
  choose a way. Whatever comes out of an egg burns in the next fire, so a bomb kicked or thrown at the right moment spoils the
  other one's harvest.
- **You never stop growing.** When the boxes are gone, painted eggs fall from the sky. The place shows three seconds
  ahead, about as far from you as from the other player. Stand there and what is inside is yours, unless there is fire.
- **Computer players are separate programs.** They get what a person sees on the screen and answer with key presses,
  over a small text protocol. Write one in any language.
- **Draw your own maps.** The workshop fills in the other half for you, marks what would not work and lets you try the map
  at once. A map is one small file, ready to send to a friend.
- **An arena for them.** Three to eight seats, round robin or knockout, one map after another, the standings beside the
  board. Every round is kept and can be watched again.
- **Deathmatch: all fight, no starting over.** One death does not send you back to the beginning. Two seconds later you are back with
  every pickup you had. Each knock-out is a point, and blowing yourself up gives it to the other side. After three minutes
  the higher score wins, and a tie goes into overtime until somebody is ahead.

There are fourteen maps. Seven have no tricks, only walls that stand in another way each time: the jungle, the night post office
with its shifted rows, the shadow theatre with two galleries around a stage, the letterpress, a dungeon set in metal type (I is a
pillar, X a box, O a bomb and a red ! means run), the low tide docks with three bridges between the shallows, and the rainy
rooftops as a small court and as a long street. The other seven put two tricks together that get in each other's way:

- **Crescent Billiards**: a kicked bomb follows the rail around the corner and goes off at the prism behind it.
- **Windsock Square**: every eight seconds a gust moves everybody one step, bombs included. A bomb pushed against a prism goes off.
- **Kite Hill**: a cord stops the bomb that rolls towards you, and the next gust carries it across.
- **Porcelain Baths**: gutters lead a kicked bomb to the tiles under the spray. Wet, it only splashes. Once the tile is dry, it blows up.
- **Cloud Steps**: rain clouds move from place to place. In the rain a bomb against a prism fizzles, a few seconds later it does not.
- **Paper Pinwheel**: the wind blows a bomb onto a paper blade, and a kick sends it around the bend.
- **Shuttle Bridge**: a cord guards one face of each prism. From any other side a bomb goes off at once.

While the countdown runs, a few words for each trick on the board tell you what it does. Random mosaic is a board nobody has
seen, a new one for every round in three sizes: one in three is plain, the others have one of these pairs. On every map the things that always hold something are easy to tell. BOMBER is a working title.

| | |
|---|---|
| ![The title](docs/images/title.jpg) | ![Bombs set each other off](docs/images/chain.jpg) |
| The title | Bombs set each other off, one after another |
| ![Deathmatch](docs/images/deathmatch.jpg) | ![The end of a deathmatch](docs/images/deathmatch_result.jpg) |
| Deathmatch: whoever falls is back after two seconds | The end of a deathmatch |
| ![Thrown over a pillar](docs/images/throw.jpg) | ![An egg on its way down](docs/images/eggs.jpg) |
| Thrown over a pillar, with the landing place marked | An egg on its way down, and both want it |
| ![Choosing a map](docs/images/maps.jpg) | ![Three seconds to choose a way to the middle](docs/images/opening.jpg) |
| Choosing a map | Three seconds to choose a way to the middle |
| ![The same jungle made of cubes](docs/images/pixel.jpg) | ![Letterpress](docs/images/letterpress.jpg) |
| The same jungle made of cubes | Letterpress: a gold X always holds something |
| ![The night post office](docs/images/post_office.jpg) | ![Shadow Theatre](docs/images/shadow_theatre.jpg) |
| The night post office: gold parcels all the way down the middle | Shadow Theatre: two galleries around the stage |
| ![Low Tide Docks](docs/images/dockyard.jpg) | ![Rainy Rooftops](docs/images/rooftops_wide.jpg) |
| Low Tide Docks: the gold buoys lie along the bridges | Rainy Rooftops: the long street |
| ![And the small court](docs/images/rooftops.jpg) | ![The five tricks](docs/images/guide.jpg) |
| And the small court | The five tricks, explained in the game |
| ![Crescent Billiards](docs/images/cue_hall.jpg) | ![Windsock Square](docs/images/windsock.jpg) |
| Crescent Billiards: curved rails, prisms, and gold in between | Windsock Square: yellow arrows, the gust comes in a second |
| ![Kite Hill](docs/images/kite_hill.jpg) | ![Porcelain Baths](docs/images/bathhouse.jpg) |
| Kite Hill: the prizes lie between the two cords | Porcelain Baths: the fire stops at the wet tile |
| ![Cloud Steps](docs/images/cloudstep.jpg) | ![Paper Pinwheel](docs/images/pinwheel.jpg) |
| Cloud Steps: two clouds are raining just now | Paper Pinwheel: the gust is on its way |
| ![Shuttle Bridge](docs/images/shuttle.jpg) | ![Random mosaic](docs/images/mosaic.jpg) |
| Shuttle Bridge: prizes on the bridge, a cord on each side | Random mosaic: four rounds, four boards |
| ![The arena](docs/images/arena.jpg) | ![The standings after three of them](docs/images/standings.jpg) |
| The arena: four computer players, six deathmatches | The standings after three of them |

## Running it (Windows)

Download `BOMBER-v2.1.0-windows.zip` from the [Releases page](../../releases), unzip it and double-click
`bomber-game.exe`. On the title press Enter twice to start a match against the computer. To play with a friend, change
the right player from Basic bot to Keyboard in the match setup. The game speaks English, Chinese and Japanese and starts in
the language of your Windows.

To build it yourself, install [Rust](https://rustup.rs/) 1.100.1 with the MSVC toolchain and run in PowerShell, in the
folder of the repository:

```powershell
cargo build --release --locked --workspace --bins
Copy-Item target/release/bomber-bot-basic.exe bots/basic/
target/release/bomber-game.exe
```

## How to play

| | Left player | Right player |
|---|---|---|
| Walk | W A S D | Arrow keys |
| Bomb | Space | Enter |

Alone at the keyboard you may use either set. All of them can be changed under Settings, Controls.

- Fire kills whoever stands in it, its owner included. The last one standing wins the round, dying together is a draw.
  First to three rounds. Mode in the match setup switches to Deathmatch, three minutes long, two or five if you like.
- Boxes hide pickups: a small coconut for one more bomb, a chili for longer fire, a feather for quicker feet. They are rare
  in ordinary boxes. Painted eggs always hold one, on the other maps gold lanterns, buoys, parcels or a gold X do.
- To kick, walk into a bomb. To throw, push squarely against a pillar and press the bomb key.
- P or Escape pauses, F11 switches full screen. While two computer players fight, 1, 2 and 4 set the speed. In the arena
  J jumps to the result.
- Gamepads work too, two at once: D-pad or stick to walk, A or the right trigger for a bomb, Start to pause. X in the
  match setup adds the second player.

The number of rounds, the time, the fuse, a shrinking field and the falling eggs can be changed before a match. All other numbers are in
[config/rules.toml](config/rules.toml), F5 reads the file again during a match.

## Draw your own map

![The map workshop](docs/images/workshop.jpg)

Open Map workshop on the title. Pick a brush on the left and paint with the mouse or with Space. The opposite half fills
itself in, so the board is the same for both players. What would not work is marked in red, a start without a way out for
example. Enter tries the map at once, F5 saves it as a small file in the folder `maps`. Send that file to a friend: put
into the `maps` folder over there, it is among the maps after the next start. [More about it](docs/maps.md#drawing-a-board).

## Write your own computer player

Put a program and a [bot.toml](bots/basic/bot.toml) into a folder under `bots/` and it shows up in the menu. Fifteen
times a second it gets a line of JSON with the board and sends one back with a direction and the bomb key. Its answer
counts eight ticks later, a little more than a tenth of a second. The [protocol](docs/bot-protocol.md) is short, and the
[example player](bot-basic/src/main.rs) shows all of it. [Scout](bots/scout/main.py) is a small one in Python.

`bomber-runner.exe` plays hundreds of rounds without a picture and counts who won and how:

```powershell
.\bomber-runner.exe --left Basic --right Basic --rounds 200 --seed 1 --jobs 4 --out replays
```

That line is for the unpacked download. After building it yourself, in the folder of the repository, the program is
`.\target\release\bomber-runner.exe`.

## Technical notes

- Written in Rust. The [rules](docs/rules.md) are a library of their own that uses whole numbers only. The same keys
  always give the same round, so a replay is just the seed and the keys, and every saved round is played again to check
  it. Every map has changed since, so recordings from before 2.1.0 ask for the version they were made with, v2.0.0 or v1.1.0.
- The picture is made with [Bevy](https://bevyengine.org/) 0.20.1. It reads the state of the rules and never changes it,
  see [how](docs/display.md).
- The [models and movements](assets/voxel/README.md) are text files. Change a letter, and a cube changes its color. The
  round jungle and the one made of cubes come from the same text, only the surface is built differently.
- Every sound and the music are [made by a program](tools/sound/README.md) in this repository, without recordings.
- A map is one file for the [layout](config/maps/post_office.toml) and one for the
  [models, light and colors](assets/themes/post_office.toml). [How to make one](docs/maps.md), or take one out again.

`core/` rules, `protocol/` connection to computer players, `runner/` matches without a picture, `bot-basic/` the example
player, `game/` the game itself, `assets/` models, maps and sounds, `tools/` small programs for making models and sounds.

Tests: `cargo test --release --locked`

## How this was made

The code was written together with AI coding assistants. The author came up with the rules and decides what stays and
what changes.

## License

[MIT](LICENSE). The libraries in the Windows program and their licenses are listed in
[LICENSES/libraries.txt](LICENSES/libraries.txt). The font is Noto Sans SC under the
[SIL Open Font License](assets/font/OFL.txt).
