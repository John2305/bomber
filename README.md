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
- **You never stop growing.** When the boxes are gone, painted eggs fall from the sky. The place shows three seconds
  ahead, about as far from you as from the other player. Stand there and what is inside is yours, unless there is fire.
- **Computer players are separate programs.** They get what a person sees on the screen and answer with key presses,
  over a small text protocol. Write one in any language.
- **Draw your own maps.** The workshop fills in the other half for you, marks what would not work and lets you try the map
  at once. A map is one small file, ready to send to a friend.
- **An arena for them.** Three to eight seats, round robin or knockout, one map after another, the standings beside the
  board. Every round is kept and can be watched again.
- **Two races besides the classic round.** In Treasure you walk over gems for one, two or three points, and the first to 22
  wins. A normal blast knocks every gem out of you, and they belong to whoever picks them up. In Sweep a river lies between
  you: each beetle you hit flies over to the other side, and whoever has none left first wins. Nobody is out for good, after
  three seconds you are back.

There are fourteen maps, each with a trick of its own. In the night post office two bombs
thrown over the same counter carry the second one a whole row further. In the billiard hall a kicked bomb follows the
curved rails around the corner. In the porcelain baths a curtain of water stops the fire, while people and bombs go
through. In the shadow theatre small screens stop the fire as well, and every time they do, they swing round and guard
the other way. The letterpress is a dungeon set in metal type: I is a pillar, X a box, O a bomb and a red ! means run. At
the low tide docks nobody and nothing gets across the water. On kite hill thin cords stop a rolling bomb, and you throw over
them. The rainy rooftops come as a small court and as a long street. Three maps were drawn in the workshop of the game: Paper
Pinwheel with its four bent ponds, Cloud Steps with water that stops the fire and screens that turn, and Shuttle Bridge
with three ways across. Windsock Square has four new ones at once: cheese that lets the fire through, crates that only open from
one side, spikes you can push, and a wind that moves everybody one step every eight seconds, bombs included. Random mosaic is a
board nobody has seen: a new one for every round, in three sizes, with up to three of the ten tricks there are.
BOMBER is a working title.

| | |
|---|---|
| ![Title](docs/images/title.jpg) | ![Bombs setting each other off](docs/images/chain.jpg) |
| The title | Bombs set each other off, one after another |
| ![A bomb in the air](docs/images/throw.jpg) | ![Result](docs/images/result.jpg) |
| Thrown over a pillar, with the landing place marked | The end of a match |
| ![The jungle made of cubes](docs/images/pixel.jpg) | ![The night post office](docs/images/post_office.jpg) |
| The same jungle made of cubes | The night post office |
| ![An egg on its way down](docs/images/eggs.jpg) | ![Choosing a map](docs/images/maps.jpg) |
| An egg on its way down, and both want it | Choosing a map |
| ![Crescent Billiards](docs/images/cue_hall.jpg) | ![Porcelain Baths](docs/images/bathhouse.jpg) |
| Crescent Billiards: a bomb takes the bend | Porcelain Baths: the water stops the fire |
| ![Letterpress](docs/images/letterpress.jpg) | ![Shadow Theatre](docs/images/shadow_theatre.jpg) |
| Letterpress: a dungeon in metal type | Shadow Theatre: screens that stop the fire and turn |
| ![Low Tide Docks](docs/images/dockyard.jpg) | ![Kite Hill](docs/images/kite_hill.jpg) |
| Low Tide Docks: two ponds and a narrow way between | Kite Hill: the cords stop a bomb that rolls |
| ![Rainy Rooftops, the street](docs/images/rooftops_wide.jpg) | ![Rainy Rooftops, the court](docs/images/rooftops.jpg) |
| Rainy Rooftops: the long street | And the small court |
| ![A tournament](docs/images/arena.jpg) | ![The standings](docs/images/standings.jpg) |
| The arena: four computer players, six matches | The standings after three of them |
| ![Random mosaic](docs/images/mosaic.jpg) | ![Paper Pinwheel](docs/images/pinwheel.jpg) |
| Random mosaic: four rounds, four boards | Paper Pinwheel: the gold box always holds something |
| ![Cloud Steps](docs/images/cloudstep.jpg) | ![Shuttle Bridge](docs/images/shuttle.jpg) |
| Cloud Steps: the screens turn when they stop the fire | Shuttle Bridge: throw twice at an envelope and the second bomb hops on |
| ![Windsock Square](docs/images/windsock.jpg) | ![The field guide](docs/images/guide.jpg) |
| Windsock Square: yellow edges, the wind comes in a second | The four new ones, explained in the game |
| ![Treasure](docs/images/treasure.jpg) | ![Sweep](docs/images/sweep.jpg) |
| Treasure: three more points and Orange has it | Sweep: every beetle you hit lands on the other side |

## Running it (Windows)

Download `BOMBER-v1.1.0-windows.zip` from the [Releases page](../../releases), unzip it and double-click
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
  First to three rounds.
- Boxes hide pickups: a small coconut for one more bomb, a chili for longer fire, a feather for quicker feet. The big
  painted eggs in the middle always hold something.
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
  it.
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
