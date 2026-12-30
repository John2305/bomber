use super::*;

const PALETTE: [&str; TOOLS.len()] = [
    "Erase", "Pillar", "Box", "Pool", "Bend", "Cord", "Breeze", "Prism", "Spray",
];
const TIPS: [&str; TOOLS.len()] = [
    "Remove a tile or a pair of mechanisms",
    "Throw a charge over a pillar",
    "Break a case to look for a pickup",
    "Blocks walking and landing",
    "Turns a rolling charge",
    "Stops a rolling charge",
    "Both markers point downwind. A gust moves players and charges every 8 seconds.",
    "Fixed points on four sides detonate incoming charges. You cannot throw over them.",
    "Paint 2–3 groups on open tiles. Switch groups. Each sprays for 6s, then rests for 4s.",
];
const ACTIONS: [&str; 8] = [
    "Turn", "Undo", "Redo", "Size", "Save", "Open", "Try it", "Back",
];

fn filename(id: &str) -> String {
    format!("maps/{}.toml", id.strip_prefix("custom_").unwrap_or(id))
}
fn status(e: &Editor, words: &Labels) -> (String, u32) {
    let msg = |key, fallback| label(words, key, fallback).to_owned();
    if !matches!(e.notice, Some(Notice::Migrated))
        && (e.invalid || matches!(e.notice, Some(Notice::Conflict(_))))
    {
        let text = match e.problems.first().map(|p| p.kind) {
            Some(Problem::Start) => msg("ed_start", "Leave two exits at each start"),
            Some(Problem::Escape) => msg("ed_escape", "Leave a turn to escape the first blast"),
            Some(Problem::Unreachable) => msg("ed_blocked", "The marked tiles are unreachable"),
            None if e.group_count() == 1 && !matches!(e.notice, Some(Notice::Conflict(_))) => msg(
                "ed_spray_needed",
                "Spray needs 2–3 groups. Switch groups and paint another pair.",
            ),
            None if bomber_core::workshop::needs_partner(&e.board)
                && !matches!(e.notice, Some(Notice::Conflict(_))) =>
            {
                msg(
                    "ed_line_needed",
                    "Add another mechanism to go with the cord.",
                )
            }
            None => msg("ed_invalid", "Make room for the entire pair"),
        };
        return (text, 0xffb69a);
    }
    match &e.notice {
        Some(Notice::Saved(id)) => (
            format!("{}  {}", msg("ed_saved", "Saved"), filename(id)),
            MINT,
        ),
        Some(Notice::Loaded(id)) => (
            format!("{}  {}", msg("ed_loaded", "Opened"), filename(id)),
            MINT,
        ),
        Some(Notice::Migrated) => (
            msg(
                "ed_migrated",
                "Updated drawing. The original file is unchanged.",
            ),
            GOLD,
        ),
        Some(Notice::Missing) => (msg("ed_no_file", "No drawings to open"), GOLD),
        Some(Notice::Io) => (msg("ed_io", "Could not read or write a drawing"), RED),
        _ => (msg("ed_ok", "Ready to play"), MINT),
    }
}

impl Canvas<'_, '_, '_> {
    pub(super) fn controls(&mut self, e: &Editor, pad: bool, words: &Labels) {
        let [w, h] = e.board.size();
        let (message, ink) = status(e, words);
        self.text(
            Area(78., 35., 210., 62.),
            label(words, "editor", "Workshop"),
            31.,
            PAPER,
        );
        self.block(Area(315., 43., 970., 47.), 12., 0x362633);
        self.text(Area(335., 43., 930., 47.), &message, 26., ink);
        self.text(
            Area(1300., 35., 211., 62.),
            &format!("{w} × {h}"),
            30.,
            GOLD,
        );

        let tool_name = |i: usize| part(words, "ed_tools", i, PALETTE[i]);
        for (i, tool) in TOOLS.iter().enumerate() {
            let a = geometry::tool(i);
            let active = i == e.brush;
            self.chip(a, 11., if active { GOLD } else { 0xf4dcba }, 0x915b40);
            if active {
                self.border(a.pad(3.), 8., 2.5, 0x964622);
                self.block(Area(a.0 + 8., a.1 + 8., 12., 12.), 6., 0xb34322);
            }
            let side = a.3 - 34.;
            let turns = if active && directional(*tool) {
                e.turn
            } else {
                0
            };
            self.icon(
                i,
                Area(a.center()[0] - side * 0.5, a.1 + 2., side, side),
                turns,
            );
            self.text(
                Area(a.0 + 7., a.1 + a.3 - 35., a.2 - 14., 31.),
                tool_name(i),
                22.,
                INK,
            );
        }
        let spray = TOOLS[e.brush] == Tool::Spray;
        let group_label = label(words, "ed_group", "Group");
        let slot = geometry::tool(TOOLS.len());
        self.chip(slot, 11., 0x433442, 0x32212e);
        self.text(Area(slot.0, slot.1, slot.2, 33.), group_label, 20., PAPER);
        for i in 0..3 {
            let area = geometry::group(i);
            let [x, y] = area.center();
            let selected = spray && e.spray_group == i;
            let ready = i < e.group_choices();
            let color = if ready { MINT } else { 0x947e85 };
            let circle = Area(x - 15., y - 25., 30., 30.);
            if selected {
                self.block(circle.pad(-2.), 17., GOLD);
            }
            self.block(circle, 15., if selected { GOLD } else { DARK });
            self.text(
                circle,
                &(i + 1).to_string(),
                22.,
                if selected { INK } else { color },
            );
            let count = e
                .board
                .features
                .spray
                .as_ref()
                .and_then(|s| s.groups.get(i as usize))
                .map_or(0, |g| g.len() / 2);
            let capacity = if w * h >= 143 { 2 } else { 1 };
            for j in 0..capacity {
                let offset = (j as f32 - (capacity - 1) as f32 * 0.5) * 13.;
                let dot = Area(x + offset - 4., y + 14., 8., 8.);
                if j < count {
                    self.block(dot, 4., MINT);
                } else {
                    self.border(dot, 4., 1.5, color);
                }
            }
        }
        let keys = if pad {
            ["Y", "LT", "RT", "Back+A", "Back+X", "Back+Y", "Start", "B"]
        } else {
            ["R", "Z", "Y", "Tab", "F5", "F9", "Enter", "Esc"]
        };
        for (i, &key) in keys.iter().enumerate() {
            let a = geometry::button(i);
            let ready = match i {
                0 if spray => e.group_choices() > 1,
                1 => !e.undo.is_empty(),
                2 => !e.redo.is_empty(),
                4 | 6 => !e.invalid,
                _ => true,
            };
            let (face, side, ink) = match (i, ready) {
                (_, false) => (0x4a3741, 0x31222c, 0xaf9292),
                (6, true) => (MINT, 0x336965, 0x1b363e),
                (4, true) => (GOLD, 0x925738, INK),
                _ => (0x78514a, 0x392631, PAPER),
            };
            self.chip(a, 12., face, side);
            self.text(
                Area(a.0 + 7., a.1, 130., a.3),
                if i == 0 && spray {
                    group_label
                } else {
                    part(words, "ed_actions", i, ACTIONS[i])
                },
                24.,
                ink,
            );
            self.block(Area(a.0 + 143., a.1 + 12., 81., 41.), 9., INK);
            self.text(
                Area(a.0 + 147., a.1 + 12., 73., 41.),
                key,
                20.,
                if ready { PAPER } else { ink },
            );
        }
        let dir = if spray {
            [" 1", " 2", " 3"][e.spray_group as usize]
        } else if directional(TOOLS[e.brush]) {
            [" ↑", " →", " ↓", " ←"][e.turn as usize]
        } else {
            ""
        };
        self.text(
            Area(58., 749., 220., 61.),
            &format!("{}{}", tool_name(e.brush), dir),
            25.,
            GOLD,
        );
        self.text(
            Area(303., 749., 994., 61.),
            part(words, "ed_tips", e.brush, TIPS[e.brush]),
            23.,
            PAPER,
        );
        self.text(
            Area(1320., 749., 220., 61.),
            label(words, "ed_mirror", "Half-turn"),
            22.,
            MINT,
        );
        let keys = if pad {
            ["D-pad", "A", "X", "LB / RB"]
        } else {
            ["WASD", "Space", "Del", "Q / E"]
        };
        let verbs = [
            label(words, "ed_move", "Move"),
            label(words, "ed_paint", "Paint"),
            tool_name(0),
            label(words, "ed_brush", "Brush"),
        ];
        for (i, (key, verb)) in keys.into_iter().zip(verbs).enumerate() {
            let x = 155. + i as f32 * 343.;
            self.block(Area(x, 822., 111., 40.), 9., 0x554051);
            self.text(Area(x + 6., 822., 99., 40.), key, 21., GOLD);
            self.text(Area(x + 116., 822., 153., 40.), verb, 21., PAPER);
        }
    }

    pub(super) fn list(&mut self, e: &Editor, pad: bool, words: &Labels) {
        let Some(list) = &e.picker else { return };
        self.child((
            self.node(Area(0., 0., 1600., 900.), 0.),
            BackgroundColor(Color::srgba(0.04, 0.025, 0.08, 0.72)),
        ));
        self.chip(Area(420., 123., 760., 671.), 25., SOIL, INK);
        self.border(Area(427., 130., 746., 657.), 20., 2., GOLD);
        let title = format!(
            "{}     {} / {}",
            label(words, "ed_choose", "Choose a drawing"),
            list.selected + 1,
            list.ids.len()
        );
        self.text(Area(558., 144., 484., 58.), &title, 31., PAPER);
        if list.ids.len() > ROWS {
            for (i, arrow) in ["←", "→"].into_iter().enumerate() {
                let a = geometry::page(i);
                self.chip(a, 10., PAPER, COPPER);
                self.text(a, arrow, 25., INK);
            }
        }
        for (i, id) in list.ids.iter().skip(list.start()).take(ROWS).enumerate() {
            let a = geometry::row(i);
            let selected = i + list.start() == list.selected;
            self.chip(a, 10., if selected { GOLD } else { WOOD }, DARK);
            self.text(
                a.pad(12.),
                &filename(id),
                24.,
                if selected { INK } else { PAPER },
            );
        }
        for (i, key) in [
            "↑",
            "↓",
            if pad { "A" } else { "Enter" },
            if pad { "B" } else { "Esc" },
        ]
        .iter()
        .enumerate()
        {
            let a = geometry::picker(i);
            self.chip(a, 10., if i == 2 { MINT } else { PAPER }, COPPER);
            let verb = match i {
                2 => part(words, "ed_actions", 5, ACTIONS[5]),
                3 => part(words, "ed_actions", 7, ACTIONS[7]),
                _ => "",
            };
            self.text(a.pad(6.), &format!("{verb}  {key}"), 23., INK);
        }
    }
}
