//! Short, silent loops. All positions are in the same units as the menu.
//! Each demonstration has a fixed number of sprites, even while paused.
use super::*;

pub(super) const DEVICES: [&str; 5] = ["groove", "prism", "spray", "breeze", "line"];

fn present(f: &bomber_core::Features) -> impl Iterator<Item = &'static str> {
    let flags = [
        !f.grooves.is_empty(),
        !f.prisms.is_empty(),
        f.spray.is_some(),
        f.breeze.is_some(),
        !f.lines.is_empty(),
    ];
    DEVICES
        .into_iter()
        .zip(flags)
        .filter_map(|(key, on)| on.then_some(key))
}

// A drawing or a random round can use the same pair with a different skin.
// Choose the interaction from the actual pieces and the noun from the art.
fn hint(key: &str, f: &bomber_core::Features, theme: &str) -> &'static str {
    match key {
        "groove" if theme == "bathhouse" => "hint_channel",
        "groove" if theme == "pinwheel" => "hint_blade",
        "groove" => "hint_groove",
        "prism" if f.spray.is_some() => "hint_prism_spray",
        "prism" => "hint_prism",
        "spray" if theme == "cloudstep" => "hint_cloud",
        // With prisms, the water card also needs to explain the wet exception.
        "spray" if !f.prisms.is_empty() => "hint_wet",
        "spray" => "hint_spray",
        "line" if f.breeze.is_some() => "hint_lift",
        "line"
            if f.lines
                .iter()
                .any(|edge| f.prisms.iter().any(|&p| edge.touches(p))) =>
        {
            "hint_guard"
        }
        "line" => "hint_line",
        "breeze" => "hint_breeze",
        _ => unreachable!("unknown device"),
    }
}

/// Reserve the outer border for the two captions. Keep the centre of the
/// clock free, even on small fields and when a map has a long custom name.
pub(super) fn opening(
    draw: &mut Draw,
    sheet: Sheet,
    s: &Session,
    snapshot: &Snapshot,
    round: &str,
    dots: f32,
    aspect: f32,
) {
    let name = map_name(s, &s.map);
    let top = -dots * 0.5;
    if beside(aspect) {
        let limit = snapshot.size[0] as f32 * 12. - 46.;
        for (label, side, ink) in [(name, -1., GOLD), (round, 1., CREAM)] {
            let w = (draw.letters.width(label) * 11. + 17.).clamp(64., limit.max(64.));
            let x = side * (34. + w * 0.5);
            let y = top + signal_y(aspect);
            draw.board(sheet, Board::Gauge, x - w * 0.5, y - 11., w, 22.);
            draw.text(
                sheet,
                label,
                x,
                y,
                draw.letters.fit(label, 11., w - 12.),
                ink,
                Side::Middle,
            );
        }
    } else {
        // On a narrow window the two player panels flank the number.
        let label = format!("{name} · {round}");
        let w = (draw.letters.width(&label) * 10. + 20.).clamp(85., 248.);
        let y = top + 70.;
        draw.board(sheet, Board::Gauge, -w * 0.5, y - 10., w, 20.);
        draw.text(
            sheet,
            &label,
            0.,
            y,
            draw.letters.fit(&label, 10., w - 12.),
            GOLD,
            Side::Middle,
        );
    }

    // Keep one strip below the last row. A drawing can have all five
    // devices. Fold those captions at a phrase boundary inside each card.
    let f = &snapshot.features;
    let compact = present(f).count() > 2;
    let (icon, em, minimum) = if compact {
        (14., 8.25, 65.)
    } else {
        (19., 9.5, 86.)
    };
    let active: Vec<_> = present(f)
        .map(|key| {
            let label = &s.language[hint(key, f, s.theme_id())];
            let lines = caption(label, compact);
            let width = lines
                .iter()
                .map(|line| draw.letters.width(line))
                .fold(0., f32::max);
            (key, lines, width, (width * em + icon + 11.).max(minimum))
        })
        .collect();
    let sum = active.iter().map(|entry| entry.3 + 3.).sum::<f32>();
    let scale = ((dots * aspect - 16.) / sum.max(1.)).min(1.);
    let mut x = (3. - sum * scale) * 0.5;
    let y = dots * 0.5 - 25.;
    for (key, lines, width, wanted) in active {
        let w = wanted * scale - 3.;
        draw.board(sheet, Board::Gauge, x, y, w, 23.);
        draw.icon(
            sheet,
            &format!("sign_{key}"),
            x + 3.,
            y + (23. - icon) / 2.,
            icon,
        );
        let size = em.min((w - icon - 10.) / width.max(1.));
        let mut centre = y + 11.5 - (lines.len() - 1) as f32 * 4.8;
        for line in lines {
            draw.text(sheet, &line, x + icon + 5., centre, size, CREAM, Side::Left);
            centre += 9.6;
        }
        x += w + 3.;
    }
}

fn caption(label: &str, compact: bool) -> Vec<String> {
    if compact && let Some((a, b)) = label.split_once('|') {
        return vec![
            a.trim_end_matches(['·', '、', '，']).trim().to_owned(),
            b.trim().to_owned(),
        ];
    }
    vec![label.replace('|', "")]
}

#[derive(Component)]
pub(crate) struct Diagram {
    centre: Vec2,
    size: f32,
    dot: f32,
    device: usize,
    part: usize,
}

fn piece(
    draw: &mut Draw,
    sheet: Sheet,
    name: &str,
    centre: Vec2,
    size: f32,
    device: usize,
    part: usize,
) {
    let image = draw.skin.icon(&mut draw.images, name);
    let node = draw.picture(
        sheet,
        image,
        centre.x - size / 2.,
        centre.y - size / 2.,
        size,
        size,
    );
    draw.commands.entity(node).insert(Diagram {
        centre,
        size,
        dot: sheet.dot,
        device,
        part,
    });
}

pub(super) fn page(draw: &mut Draw, sheet: Sheet, s: &Session) {
    let t = &s.language;
    for (i, key) in DEVICES.into_iter().enumerate() {
        let y = -83. + 41. * i as f32;
        draw.board(sheet, Board::Note, -188., y - 19., 376., 38.);
        draw.board(sheet, Board::Slate, -184., y - 16., 98., 32.);
        let pos = Vec2::new(-135., y);
        let name = &t[&format!("device_{key}")];
        draw.text(
            sheet,
            name,
            -79.,
            y,
            draw.letters.fit(name, 10.5, 59.),
            GOLD,
            Side::Left,
        );
        for (j, line) in t[&format!("guide_{key}")].split('|').enumerate() {
            draw.text(
                sheet,
                line,
                -16.,
                y - 5.7 + 11.4 * j as f32,
                draw.letters.fit(line, 8.5, 198.),
                CREAM,
                Side::Left,
            );
        }
        for k in -2..=2 {
            let x = pos.x + k as f32 * 18.;
            let node = draw.node(sheet, x - 8.4, y - 8.4, 16.8, 16.8);
            let bg = draw
                .commands
                .spawn((
                    node,
                    BackgroundColor(color(if k % 2 == 0 {
                        [68, 84, 87]
                    } else {
                        [58, 72, 76]
                    })),
                ))
                .id();
            draw.commands.entity(sheet.root).add_child(bg);
        }
        let symbol = format!("sign_{key}");
        let mut add = |name: &str, x: f32, dy: f32, size: f32, part: usize| {
            piece(draw, sheet, name, pos + Vec2::new(x, dy), size, i, part)
        };
        match i {
            0 => add(&symbol, 18., 5., 19., 1),
            1 => {
                add(&symbol, 18., 0., 24., 1);
                add("sign_burst", 0., 0., 32., 2);
                add("sign_burst", -18., 0., 18., 3);
            }
            2 => {
                add("sign_ripple", 0., 1., 24., 1);
                add("sign_ripple", 0., 1., 24., 2);
                add(&symbol, 0., 0., 19., 3);
                for j in 0..4 {
                    add("sign_drop", 0., -1., 8., 4 + j)
                }
            }
            3 => add(&symbol, -13., 0., 21., 1),
            _ => {
                add("sign_line", 9., 0., 26., 1);
                add("sign_breeze", -22., 0., 17., 2);
            }
        }
        add("bomb", 0., 0., 17., 0);
    }
    draw.row(sheet, &t["back"], None, 0., 119., 90., true);
}

// Fraction of a loop shown in each state. The bomb stops one tile short
// of a prism, moves up a bend and waits at a cord until a gust arrives.
fn pose(i: usize, part: usize, t: f32) -> (Vec2, f32, f32) {
    let target = if t.rem_euclid(2.) < 1. { 0. } else { 18. };
    let t = t.fract();
    let mut delta = Vec2::ZERO;
    let mut scale = 1.;
    let mut alpha = 1.;
    let step = |start: f32, end: f32| ((t - start) / (end - start)).clamp(0., 1.);
    match (i, part) {
        (0, 0) => {
            delta.x = -36. + 54. * step(0.08, 0.61);
            delta.y = 5. - 13. * step(0.61, 0.78);
            alpha = 1. - step(0.80, 0.95);
        }
        (1, 0) => {
            delta.x = -36. + 36. * step(0.08, 0.47);
            alpha = 1. - step(0.46, 0.48);
        }
        (1, 2 | 3) => {
            scale = step(0.47, 0.54) - 0.25 * step(0.55, 0.69);
            alpha = step(0.46, 0.49) - step(0.68, 0.80);
        }
        (2, 0) => {
            delta.x = -36. + (36. + target) * step(0.07, 0.48);
            scale = 1. - step(0.49, 0.58);
        }
        (2, 1 | 2) => {
            let k = (t * 3. + 0.5 * part as f32).fract();
            alpha = (1. - k) * (1. - step(0.51, 0.60));
            scale = 0.36 + 0.89 * k;
        }
        (2, 3) => {
            delta.y = -4.5 + 1.8 * (t * 14.).sin();
            alpha = 0.92 * (1. - step(0.51, 0.6));
        }
        (2, n) => {
            let k = step(0.50, 0.77);
            delta.x = (n as f32 - 5.5) * 11. * k;
            delta.y = 18. * k * k - (if n == 4 || n == 7 { 14. } else { 27. }) * k;
            alpha = step(0.50, 0.53) - step(0.68, 0.77);
        }
        (3, 0) => delta.x = 18. * step(0.49, 0.64),
        (3, 1) => {
            delta.x = -16. + 25. * step(0.31, 0.68);
            alpha = 0.55 + 0.45 * (t * 13.).sin().abs();
        }
        (4, 0) => delta.x = -36. + 36. * step(0.02, 0.34) + 18. * step(0.68, 0.82),
        (4, 1) => delta.x = 1.65 * (t * 59.).sin() * (step(0.335, 0.36) - step(0.36, 0.54)),
        (4, 2) => {
            delta.x = -10. + 26. * step(0.49, 0.83);
            alpha = step(0.42, 0.54) - step(0.76, 0.9);
        }
        _ => {}
    }
    if part == 0 {
        alpha *= step(0., 0.05) - step(0.90, 1.);
    } else if i == 2 {
        delta.x += target;
    }
    (delta, scale, alpha)
}

pub(crate) fn animate(
    time: Res<Time<Real>>,
    mut parts: Query<(&Diagram, &mut Node, &mut ImageNode)>,
) {
    for (d, mut node, mut image) in &mut parts {
        let cycle = [2.25, 2.5, 2.8, 2.9, 3.35][d.device];
        let (delta, scale, alpha) = pose(d.device, d.part, time.elapsed_secs() / cycle);
        let size = d.size * scale;
        let at = d.centre + delta - Vec2::splat(size * 0.5);
        node.left = vh(at.x * d.dot);
        node.top = vh(at.y * d.dot);
        node.width = vh(size * d.dot);
        node.height = vh(size * d.dot);
        image.color = Color::srgba(1., 1., 1., alpha);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn busy_drawings_fold_hints_without_adding_a_row_of_cards() {
        let english = "Cords stop bombs ·| Gusts lift them over";
        assert_eq!(
            caption(english, false),
            ["Cords stop bombs · Gusts lift them over"]
        );
        assert_eq!(
            caption(english, true),
            ["Cords stop bombs", "Gusts lift them over"]
        );
        assert_eq!(
            caption("弯轨　|踢进开口拐弯", true),
            ["弯轨", "踢进开口拐弯"]
        );
        assert_eq!(
            caption("笛の1秒後、|風で人と爆弾が動く", true),
            ["笛の1秒後", "風で人と爆弾が動く"]
        );
        assert_eq!(caption("No break", true), ["No break"]);
    }
    #[test]
    fn countdown_uses_only_mechanisms_on_the_current_board() {
        let mut f = bomber_core::Features::default();
        assert!(present(&f).next().is_none());
        f.prisms = vec![[2, 3], [8, 7]];
        f.spray = Some(bomber_core::Spray::new(vec![
            vec![[3, 2], [9, 8]],
            vec![[3, 4], [9, 6]],
        ]));
        for (theme, water) in [("cloudstep", "hint_cloud"), ("mosaic", "hint_wet")] {
            let cards: Vec<_> = present(&f).map(|key| (key, hint(key, &f, theme))).collect();
            assert_eq!(cards, [("prism", "hint_prism_spray"), ("spray", water)]);
        }
    }
    #[test]
    fn all_mosaic_sizes_use_the_icons_for_the_current_seed() {
        use bomber_core::mosaic::{Blueprint, SIZES};
        for (seeds, expected) in [
            ([9, 5, 2], ""),
            ([3, 85, 29], "groove prism"),
            ([24, 21, 163], "prism breeze"),
            ([8, 52, 46], "breeze line"),
            ([23, 13, 66], "groove spray"),
            ([61, 28, 68], "prism spray"),
            ([1, 11, 27], "groove breeze"),
            ([147, 73, 15], "prism line"),
        ] {
            for (seed, size) in seeds.into_iter().zip(SIZES) {
                let board = Blueprint::generate(seed).unwrap();
                assert_eq!(board.size(), size);
                let keys = present(&board.features).collect::<Vec<_>>();
                assert_eq!(keys.join(" "), expected, "seed {seed}");
                for key in keys {
                    let label = hint(key, &board.features, "mosaic");
                    assert!(!matches!(
                        label,
                        "hint_channel" | "hint_cloud" | "hint_blade"
                    ));
                }
            }
        }
    }

    #[test]
    fn countdown_tracks_the_pair_when_a_drawing_has_the_same_skin() {
        use bomber_core::{Breeze, Dir, Edge, Features, Spray};
        let mut f = Features {
            lines: vec![Edge {
                at: [1, 1],
                dir: Dir::Right,
                len: 1,
            }],
            ..Default::default()
        };
        assert_eq!(hint("line", &f, "mosaic"), "hint_line");
        f.prisms = vec![[4, 1]];
        assert_eq!(hint("line", &f, "mosaic"), "hint_line");
        for prism in [[1, 1], [2, 1]] {
            f.prisms = vec![prism];
            assert_eq!(hint("line", &f, "mosaic"), "hint_guard");
        }
        f.prisms.clear();
        f.breeze = Some(Breeze::new([[1, 2], [8, 4]], Dir::Right));
        assert_eq!(hint("line", &f, "mosaic"), "hint_lift");
        f.prisms = vec![[4, 2], [6, 5]];
        assert_eq!(hint("prism", &f, "mosaic"), "hint_prism");
        f.spray = Some(Spray::new(vec![vec![[3, 2], [7, 5]], vec![[3, 4], [7, 3]]]));
        assert_eq!(hint("prism", &f, "mosaic"), "hint_prism_spray");
        assert_eq!(hint("spray", &f, "cloudstep"), "hint_cloud");
        assert_eq!(hint("spray", &f, "mosaic"), "hint_wet");
        f.prisms.clear();
        assert_eq!(hint("spray", &f, "mosaic"), "hint_spray");
    }

    #[test]
    fn each_loop_shows_a_distinct_contact() {
        let bomb = |i, t| pose(i, 0, t);
        assert!(bomb(0, 0.75).0.y < 0.);
        assert_eq!(bomb(1, 0.55).2, 0.);
        assert!(pose(1, 2, 0.55).2 > 0.);
        assert_eq!(bomb(2, 0.6).1, 0.);
        assert_eq!(pose(2, 3, 0.72).2, 0.);
        assert_eq!(pose(2, 3, 1.25).0.x, 18.);
        assert_eq!(bomb(2, 1.5).0.x, 18.);
        assert_eq!(bomb(3, 0.8).0.x, 18.);
        assert_eq!(bomb(4, 0.45).0.x, 0.);
        assert_eq!(bomb(4, 0.85).0.x, 18.);
    }
}
