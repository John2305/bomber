[English](README.md) | **简体中文** | [日本語](README.ja.md)

# BOMBER

一台电脑上两个人对打的炸弹游戏，场地是一小块丛林。两个小人是小方块堆的，别的都圆润立体。可以两个人用同一个键盘打，
可以跟电脑打，也可以坐着看两个电脑打。

![丛林里的一局](docs/images/play.jpg)

跟别的炸弹游戏不一样的地方：

- **开局人人会踢。** 朝炸弹走，它就滚出去，撞上东西才停。对面可以一脚踢回来。
- **炸弹能扔过石柱。** 顶着石柱按炸弹键，炸弹落到柱子后面。那里已经有一颗的话，再往前弹一次。
- **开局不磨蹭。** 每人头四颗是种子荚，一秒就开，只炸箱子，不伤人。
- **一直有得长。** 箱子炸光以后，天上会掉彩蛋。落点提前三秒亮出来，离两个人差不多远。站到那里，里面的道具就是你的，着着火就煎了。
- **电脑玩家是单独的程序。** 它看到的跟人在屏幕上看到的一样多，用一套很短的文字协议回答按什么键。用什么语言写都行。
- **地图自己画。** 工坊会替你把对面那一半补上，画得不行的地方当场标出来，按一下就能试玩。一张地图是一个小文件，发给朋友就能打。
- **还有给它们的擂台。** 三到八个位子，循环赛或者淘汰赛，一场换一张地图，胜负表就在场地旁边。每一局都存着，想看哪局看哪局。
- **除了经典，还有两种玩法。** 夺宝：踩到宝石得一分、两分或者三分，先到 22 分赢。被普通火焰炸到，身上的宝石全掉出来，谁捡到算谁的。
  清怪：中间隔着一条河，炸掉一只甲虫，对岸就多一只，谁先把自己这边炸光谁赢。被炸到也不出局，三秒后回来接着打。

一共十四张地图，每张有自己的花样。夜班邮局里，隔着同一个柜台连扔两颗，第二颗会借着第一颗再跳过一排。月牙球房里，踢出去的
炸弹会顺着地上的弯轨拐弯。蓝瓷澡堂里，水帘能挡住火，人和炸弹都穿得过去。
皮影戏台上有几扇小屏风，挡一次火就转个方向。活字地牢是铅字排出来的：I 是柱子，X 是箱子，O 是炸弹，看见红色的 ! 就快跑。
退潮船坞中间是水，谁也过不去。纸鸢坡上拉着风筝线，拦得住滚过来的炸弹，扔可以越过去。雨后屋顶有两种大小，小院和长街。
有三张是在游戏自己的工坊里画出来的：折纸风车有四道弯弯的水，云梯折廊有挡火的水帘和会转的屏风，飞梭桥有三条路可以过。
风标广场上一口气有四样新的：火能穿过去的奶酪砖，只从一面炸得开的砖，能推的钉子，还有每八秒刮一次的海风，把人和炸弹一起往前吹一格。
还有随机拼图，每一局现拼一张谁也没见过的，三种大小，从十种花样里混进来最多三种。
BOMBER 是暂时的名字。

| | |
|---|---|
| ![标题](docs/images/title.jpg) | ![连着爆](docs/images/chain.jpg) |
| 标题 | 一颗引爆一颗 |
| ![扔到半空](docs/images/throw.jpg) | ![结果](docs/images/result.jpg) |
| 扔过石柱，落点有标记 | 一场打完 |
| ![方块丛林](docs/images/pixel.jpg) | ![夜班邮局](docs/images/post_office.jpg) |
| 同一片丛林，方块堆的 | 夜班邮局 |
| ![蛋掉下来了](docs/images/eggs.jpg) | ![选地图](docs/images/maps.jpg) |
| 蛋正在掉下来，两个人都想要 | 选地图 |
| ![月牙球房](docs/images/cue_hall.jpg) | ![蓝瓷澡堂](docs/images/bathhouse.jpg) |
| 月牙球房，炸弹正在拐弯 | 蓝瓷澡堂，火被水帘挡住 |
| ![活字地牢](docs/images/letterpress.jpg) | ![皮影戏台](docs/images/shadow_theatre.jpg) |
| 活字地牢，铅字排成的地下城 | 皮影戏台，屏风挡了火就转向 |
| ![退潮船坞](docs/images/dockyard.jpg) | ![纸鸢坡](docs/images/kite_hill.jpg) |
| 退潮船坞，两个水池夹着一条窄道 | 纸鸢坡，风筝线拦住滚过来的炸弹 |
| ![雨后屋顶 长街](docs/images/rooftops_wide.jpg) | ![雨后屋顶 小院](docs/images/rooftops.jpg) |
| 雨后屋顶，长街 | 雨后屋顶，小院 |
| ![擂台](docs/images/arena.jpg) | ![胜负表](docs/images/standings.jpg) |
| 擂台，四个电脑打六场 | 打完三场的胜负表 |
| ![随机拼图](docs/images/mosaic.jpg) | ![折纸风车](docs/images/pinwheel.jpg) |
| 随机拼图，四局四张图 | 折纸风车，中间的金盒里一定有东西 |
| ![云梯折廊](docs/images/cloudstep.jpg) | ![飞梭桥](docs/images/shuttle.jpg) |
| 云梯折廊，屏风挡了火就转向 | 飞梭桥，朝信封连扔两颗，后一颗会接着跳 |
| ![风标广场](docs/images/windsock.jpg) | ![机关图解](docs/images/guide.jpg) |
| 风标广场，边框变黄，一秒后起风 | 四样新机关，游戏里有图解 |
| ![夺宝](docs/images/treasure.jpg) | ![清怪](docs/images/sweep.jpg) |
| 夺宝，橙方再拿三分就赢 | 清怪，炸掉的甲虫都落到对岸去 |

## 怎么玩起来（Windows）

到 [Releases](../../releases) 下载 `BOMBER-v1.1.0-windows.zip`，解压，双击 `bomber-game.exe`。标题画面按两下回车，就跟电脑开打。
想两个人打，在对战设置里把右边的「谁来玩」改成「键盘」。游戏有中文、英文、日文，第一次打开跟着 Windows 的语言。

自己编译：装好 [Rust](https://rustup.rs/) 1.100.1（MSVC 工具链），在仓库文件夹里用 PowerShell 运行：

```powershell
cargo build --release --locked --workspace --bins
Copy-Item target/release/bomber-bot-basic.exe bots/basic/
target/release/bomber-game.exe
```

## 玩法

| | 左边 | 右边 |
|---|---|---|
| 走 | W A S D | 方向键 |
| 放炸弹 | 空格 | 回车 |

一个人玩时，两套键都能用。所有的键都能在「设置」的「按键设置」里改。

- 站在火里就倒下，自己的火也算。最后站着的赢这一局，一起倒下算平局。先赢三局。
- 箱子里藏着道具：小椰子多放一颗，辣椒火更远，羽毛跑更快。中间的大彩蛋里一定有东西。
- 朝炸弹走就是踢。正对石柱顶住，再按炸弹键，就是扔。
- P 或 Esc 暂停，F11 全屏。看电脑对打时，1、2、4 调快慢。擂台上按 J 直接看结果。
- 手柄也能用，两个一起：十字键或摇杆走，A 或右扳机放炸弹，Start 暂停。对战设置里按 X，第二个人就加进来。

开打前可以改几胜、几分钟、炸弹几秒、要不要缩圈、要不要天上掉蛋。别的数字都在 [config/rules.toml](config/rules.toml)，对战中按 F5 重新读。

## 自己画地图

![地图工坊](docs/images/workshop.jpg)

标题里选「地图工坊」。左边挑一支笔，用鼠标点，或者按空格画。对面那一半会自己补上，两个人拿到的永远一样。画得不行的地方当场标红，
比如起点没有退路。按回车马上试玩，按 F5 存成 `maps` 文件夹里的一个小文件。把它发给朋友，放进对方的 `maps`，下次打开游戏，
选地图的时候就有了。更多见[说明](docs/maps.md#drawing-a-board)。

## 写一个自己的电脑玩家

在 `bots/` 下面建一个文件夹，放进程序和 [bot.toml](bots/basic/bot.toml)，菜单里就会多出它。游戏每秒发给它 15 次场上的样子，
一行 JSON，它回一行：往哪走，按不按炸弹。它的回答要过 8 步才生效，也就是一秒的十分之一多一点。
[协议](docs/bot-protocol.md)很短，[例子](bot-basic/src/main.rs)里全用到了。[Scout](bots/scout/main.py) 是用 Python 写的一个小的。

`bomber-runner.exe` 不开画面，一口气打几百局，数谁赢了、怎么赢的：

```powershell
.\bomber-runner.exe --left Basic --right Basic --rounds 200 --seed 1 --jobs 4 --out replays
```

这一行是在解压出来的文件夹里用的。自己编译的话，在仓库文件夹里，程序是 `.\target\release\bomber-runner.exe`。

## 技术上

- 用 Rust 写。[规则](docs/rules.md)单独是一个库，只用整数，同样的按键永远得到同样的一局。所以回放只存种子和按键，
  每一局存完都会重跑一遍来核对。
- 画面用 [Bevy](https://bevyengine.org/) 0.20.1。它只读规则的状态，不改，见[说明](docs/display.md)。
- [模型和动作](assets/voxel/README.md)都是文字文件，改一个字母，就有一个方块换颜色。圆润的丛林和方块的丛林用的是同一份文字，
  只是表面的做法不同。
- 所有的声音和音乐都是仓库里的[程序](tools/sound/README.md)算出来的，没有录音。
- 一张地图是两个文件：一个写[布局](config/maps/post_office.toml)，一个写[模型、光和颜色](assets/themes/post_office.toml)。
  怎么做一张、怎么拿掉一张，见[说明](docs/maps.md)。

`core/` 规则，`protocol/` 跟电脑玩家说话，`runner/` 不开画面的对战，`bot-basic/` 电脑玩家的例子，`game/` 游戏本体，
`assets/` 模型、地图和声音，`tools/` 做模型和声音的小程序。

测试：`cargo test --release --locked`

## 怎么做出来的

代码是跟 AI 编程助手一起写的。规则是作者想的，留什么、改什么也由作者决定。

## 许可

[MIT](LICENSE)。Windows 程序里用到的库和它们的许可列在 [LICENSES/libraries.txt](LICENSES/libraries.txt)。
字体是 Noto Sans SC，许可是 [SIL Open Font License](assets/font/OFL.txt)。
