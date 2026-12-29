//! Labels: what both players carry, the time, and the pages of the menu.
//!
//! Everything is laid out in dots, which are as large as the cubes on the
//! field, counted from the middle of the screen.
use crate::{
    menu::{Page, Row},
    scene::{Frame, Lens, View, beside},
    session::{Phase, Session, Tally},
    settings::LOUD,
    skin::{Board, CREAM, DIM, GOLD, IVORY, Ink, RED, ROLES, Sign, Skin, color},
    view::Snapshot,
    words::Letters,
};
use bevy::{
    ecs::system::SystemParam,
    prelude::*,
    text::{FontSize, LineBreak},
};

pub(crate) mod gifts;

/// Pictures of the two characters and of the pickups.
const FACES: [&str; 2] = ["face_tide", "face_star"];
/// On the bright bar behind the chosen row.
const DARK: Ink = [44, 24, 14];

/// Jumps up in size for a moment, to show that a number has changed.
#[derive(Component)]
pub struct Pop(f32, f32);

#[derive(Clone, Copy, PartialEq)]
enum Side {
    Left,
    Middle,
    Right,
}
#[derive(SystemParam)]
pub struct Draw<'w, 's> {
    commands: Commands<'w, 's>,
    images: ResMut<'w, Assets<Image>>,
    skin: ResMut<'w, Skin>,
    letters: Res<'w, Letters>,
    view: Res<'w, View>,
}
/// Somewhere to draw. `dot` is the size of a dot as a share of the height of
/// the screen in percent.
#[derive(Clone, Copy)]
struct Sheet {
    root: Entity,
    dot: f32,
}
impl Draw<'_, '_> {
    /// An empty layer with its origin in the middle of the screen.
    fn sheet(&mut self, dot: f32, order: i32) -> Sheet {
        let root = self
            .commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(50),
                    top: percent(50),
                    width: px(0),
                    height: px(0),
                    ..default()
                },
                UiTargetCamera(self.view.camera),
                GlobalZIndex(order),
            ))
            .id();
        Sheet { root, dot }
    }
    fn node(&self, s: Sheet, x: f32, y: f32, w: f32, h: f32) -> Node {
        Node {
            position_type: PositionType::Absolute,
            left: vh(x * s.dot),
            top: vh(y * s.dot),
            width: vh(w * s.dot),
            height: vh(h * s.dot),
            ..default()
        }
    }
    fn picture(
        &mut self,
        s: Sheet,
        image: Handle<Image>,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    ) -> Entity {
        let node = self.node(s, x, y, w, h);
        let e = self.commands.spawn((ImageNode::new(image), node)).id();
        self.commands.entity(s.root).add_child(e);
        e
    }
    fn board(&mut self, s: Sheet, kind: Board, x: f32, y: f32, w: f32, h: f32) {
        let image = self.skin.board(&mut self.images, kind, w as i32, h as i32);
        self.picture(s, image, x, y, w, h);
    }
    fn icon(&mut self, s: Sheet, name: &str, x: f32, y: f32, size: f32) {
        let image = self.skin.icon(&mut self.images, name);
        self.picture(s, image, x, y, size, size);
    }
    fn sign(&mut self, s: Sheet, kind: Sign, x: f32, y: f32, scale: f32) -> Entity {
        let (image, size) = self.skin.sign(&mut self.images, kind);
        self.picture(s, image, x, y, size.x * scale, size.y * scale)
    }
    /// Numbers share the label face. Keep y at the top of the nine-dot slot.
    #[allow(clippy::too_many_arguments)]
    fn number(
        &mut self,
        s: Sheet,
        v: &str,
        x: f32,
        y: f32,
        scale: f32,
        ink: Ink,
        side: Side,
    ) -> Entity {
        self.text(s, v, x, y + 4.5 * scale, 9.5 * scale, ink, side)
    }
    /// One line of text around the height y. x is its left, middle or right.
    #[allow(clippy::too_many_arguments)]
    fn text(
        &mut self,
        s: Sheet,
        v: &str,
        x: f32,
        y: f32,
        size: f32,
        ink: Ink,
        side: Side,
    ) -> Entity {
        const ROOM: f32 = 400.;
        let (left, justify) = match side {
            Side::Left => (x, JustifyContent::FlexStart),
            Side::Middle => (x - ROOM / 2., JustifyContent::Center),
            Side::Right => (x - ROOM, JustifyContent::FlexEnd),
        };
        let mut line = self.node(s, left, y - size, ROOM, size * 2.);
        line.justify_content = justify;
        line.align_items = AlignItems::Center;
        let line = self.commands.spawn(line).id();
        self.commands.entity(s.root).add_child(line);
        let mut e = self.commands.spawn((
            Text::new(v),
            TextFont {
                font: self.letters.font.clone().into(),
                font_size: FontSize::Vh(size * s.dot),
                weight: self.letters.weight,
                ..default()
            },
            TextColor(color(ink)),
            TextLayout::new(Justify::Left, LineBreak::NoWrap),
        ));
        if ink != DARK {
            e.insert(TextShadow {
                offset: Vec2::splat(size * 0.13),
                color: Color::srgba(0.03, 0.03, 0.02, 0.85),
            });
        }
        let e = e.id();
        self.commands.entity(line).add_child(e);
        e
    }
    /// One choice of a page, `w` wide around x. The value stands on the right.
    #[allow(clippy::too_many_arguments)]
    fn row(
        &mut self,
        s: Sheet,
        label: &str,
        value: Option<Value>,
        x: f32,
        y: f32,
        w: f32,
        on: bool,
    ) {
        const HIGH: f32 = 17.;
        let ink = if on { DARK } else { IVORY };
        if on {
            self.board(s, Board::Bar, x - w / 2., y - HIGH / 2., w, HIGH);
        }
        let Some(value) = value else {
            self.text(
                s,
                label,
                x,
                y,
                self.letters.fit(label, 9.5, w - 12.),
                ink,
                Side::Middle,
            );
            return;
        };
        self.text(
            s,
            label,
            x - w / 2. + 9.,
            y,
            self.letters.fit(label, 8.5, w - 95.),
            ink,
            Side::Left,
        );
        let right = x + w / 2. - 9.;
        match value {
            Value::Text(v, tint) => {
                let ink = if on { DARK } else { tint };
                // Room for the longest value between the arrows.
                let middle = right - 34.;
                let v = self.letters.shorten(&v, 10.2);
                self.text(
                    s,
                    &v,
                    middle,
                    y,
                    self.letters.fit(&v, 8.5, 60.),
                    ink,
                    Side::Middle,
                );
                if on {
                    self.sign(s, Sign::Arrow(false), right - 72., y - 3.5, 1.);
                    self.sign(s, Sign::Arrow(true), right, y - 3.5, 1.);
                }
            }
            Value::Steps(n) => {
                for i in 0..LOUD {
                    let x = right - 6. * (LOUD - i) as f32 + 1.;
                    self.sign(s, Sign::Pip(i < n), x, y - 3., 1.);
                }
            }
        }
    }
}
enum Value {
    Text(String, Ink),
    Steps(u8),
}
fn plain(v: impl Into<String>) -> Option<Value> {
    Some(Value::Text(v.into(), CREAM))
}

/// One layer on display: what it was made from, and its root.
#[derive(Default)]
pub struct Layer {
    made: String,
    root: Option<Entity>,
}
impl Layer {
    /// Whether the layer has to be drawn again. Clears it if so.
    fn stale(&mut self, draw: &mut Draw, wanted: String) -> bool {
        if self.made == wanted {
            return false;
        }
        if let Some(e) = self.root.take() {
            draw.commands.entity(e).despawn()
        }
        self.made = wanted;
        !self.made.is_empty()
    }
}

/// What one seat carries, as far as it is on display.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bag {
    seat: usize,
    role: usize,
    won: u32,
    free: i32,
    bombs: i32,
    fire: i32,
    speed: i32,
    quick: u32,
    alive: bool,
}
fn bag(s: &Session, seat: usize) -> Bag {
    let p = &s.world.players[seat];
    let r = &s.world.rules;
    Bag {
        seat,
        role: s.roles[seat],
        won: s.score[seat],
        free: s.world.free(seat),
        bombs: p.bombs,
        fire: p.fire,
        speed: (p.speed - r.speed) / r.speed_gain.max(1),
        quick: p.quick_left,
        alive: p.alive,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn draw(
    mut draw: Draw,
    s: Res<Session>,
    snapshot: Res<Snapshot>,
    time: Res<Time<Real>>,
    camera: Query<(&Camera, &GlobalTransform)>,
    mut lens: ResMut<Lens>,
    mut layers: Local<[Layer; 7]>,
    mut fade: Local<Option<(u64, bool)>>,
) {
    let Ok((camera, eye)) = camera.get(draw.view.camera) else {
        return;
    };
    let size = camera.logical_target_size().unwrap_or(Vec2::new(16., 9.));
    let aspect = size.x / size.y;
    let frame = Frame::field(snapshot.size, aspect);
    let dots = 24. * frame.height.max(frame.width / aspect);
    let page = s.page();
    let board = snapshot.phase != Phase::Menu;

    // A cut between pictures is hidden by a short fade.
    let scene = (snapshot.round, page == Some(Page::Result));
    if fade.replace(scene).is_some_and(|last| last != scene) {
        lens.dark = 1.;
    }
    let dt = time.delta_secs().min(0.05);
    let (dark, gray) = if s.paused { (0.5, 0.75) } else { (0., 0.) };
    let k = 1. - (-9. * dt).exp();
    lens.dark += (dark - lens.dark) * k;
    lens.gray += (gray - lens.gray) * k;

    // Both sides.
    for seat in 0..2.min(s.input.len()) {
        let b = bag(&s, seat);
        let wanted = if board {
            format!(
                "{b:?}{}{dots}{aspect}{:?}",
                s.world.rules.wins,
                (snapshot.size, s.settings.language)
            )
        } else {
            String::new()
        };
        if layers[seat].stale(&mut draw, wanted) {
            let sheet = draw.sheet(100. / dots, 1);
            layers[seat].root = Some(sheet.root);
            let wide = dots * aspect / 2.;
            if beside(aspect) {
                let x = side_center(snapshot.size[0], wide);
                let x = if seat % 2 == 0 { -x } else { x };
                tall(&mut draw, sheet, &s, x, b);
            } else {
                let x = wide - 84.;
                let x = if seat % 2 == 0 { -x } else { x };
                flat(&mut draw, sheet, &s, x, -dots / 2. + 30., b);
            }
        }
    }

    // The time.
    let r = &s.world.rules;
    let secs = r.limit().saturating_sub(s.world.tick).div_ceil(r.tick_rate);
    let clock = if r.minutes == 0 {
        "∞".to_owned()
    } else {
        format!("{}:{:02}", secs / 60, secs % 60)
    };
    let hurry = r.minutes > 0 && secs <= 30;
    let wanted = if board {
        format!(
            "{clock}{dots}{}{}{}{:?}",
            s.speed,
            s.playback,
            beside(aspect),
            s.settings.language
        )
    } else {
        String::new()
    };
    if layers[2].stale(&mut draw, wanted) {
        let sheet = draw.sheet(100. / dots, 1);
        layers[2].root = Some(sheet.root);
        let top = -dots / 2. + if beside(aspect) { 1. } else { 8. };
        let face = if hurry { Board::Slate } else { Board::Wood };
        draw.board(sheet, face, -32., top, 64., 21.);
        if hurry && secs >= 29 && beside(aspect) {
            draw.board(sheet, Board::Bar, -109., top + 1., 74., 19.);
            draw.text(
                sheet,
                &s.language["last_thirty"],
                -72.,
                top + 10.5,
                draw.letters.fit(&s.language["last_thirty"], 10., 69.),
                DARK,
                Side::Middle,
            );
        }
        let ink = if hurry { [255, 146, 95] } else { CREAM };
        let e = draw.number(sheet, &clock, 0., top + 2., 1.9, ink, Side::Middle);
        if hurry {
            draw.commands.entity(e).insert(Pop(0., 0.24));
        }
        let mut notes = vec![];
        if s.playback {
            notes.push(s.language["replay"].clone());
        }
        if s.speed > 1 {
            notes.push(format!("{} {}", s.speed, s.language["rate"]));
        }
        if !notes.is_empty() {
            let text = notes.join("　");
            let width = (text.chars().count() as f32 * 8. + 14.).min(94.);
            let (x, y) = if beside(aspect) {
                (34. + width / 2., top + 10.5)
            } else {
                (0., top + 31.)
            };
            draw.board(sheet, Board::Slate, x - width / 2., y - 9., width, 18.);
            draw.text(
                sheet,
                &text,
                x,
                y,
                draw.letters.fit(&text, 8., width - 8.),
                IVORY,
                Side::Middle,
            );
        }
    }

    // Above the big words.
    let line = match s.phase {
        Phase::Loading if board && page.is_none() => s.language["loading"].clone(),
        Phase::Ready if page.is_none() => {
            let round = s.language["round"].replace("{}", &(s.round() + 1).to_string());
            if crate::sound::point(&s) {
                format!("{} · {round}", s.language["matchpoint"])
            } else {
                round
            }
        }
        Phase::Break if page.is_none() => s.language["skip"].clone(),
        _ => String::new(),
    };
    let wanted = if line.is_empty() {
        line.clone()
    } else {
        format!("{line}{dots}")
    };
    if layers[3].stale(&mut draw, wanted) {
        let sheet = draw.sheet(100. / dots, 2);
        layers[3].root = Some(sheet.root);
        let w = line.chars().count() as f32 * 12. + 24.;
        let w = w.min(180.);
        if s.phase == Phase::Break {
            draw.board(sheet, Board::Slate, -w / 2., 22., w, 21.);
            draw.text(
                sheet,
                &line,
                0.,
                32.5,
                draw.letters.fit(&line, 10., w - 8.),
                IVORY,
                Side::Middle,
            );
        } else {
            draw.board(sheet, Board::Slate, -w / 2., -82., w, 25.);
            draw.text(
                sheet,
                &line,
                0.,
                -69.5,
                draw.letters.fit(&line, 11.5, w - 8.),
                GOLD,
                Side::Middle,
            );
        }
    }

    // What the players say. A bubble follows its player.
    for seat in 0..2.min(s.input.len()) {
        let layer = &mut layers[4 + seat];
        let note = &s.notes[seat];
        let shown = board && page.is_none() && s.world.players[seat].alive && !note.is_empty();
        let wanted = if shown {
            format!("{note}{dots}")
        } else {
            String::new()
        };
        let dot = 100. / dots;
        let w = (note
            .chars()
            .map(|c| if c.is_ascii() { 3.6 } else { 6.4 })
            .sum::<f32>()
            + 10.)
            .ceil();
        if layer.stale(&mut draw, wanted) {
            let sheet = draw.sheet(dot, 0);
            layer.root = Some(sheet.root);
            draw.board(sheet, Board::Note, -w / 2., -12., w, 12.);
            draw.text(sheet, note, 0., -6., 6.2, CREAM, Side::Middle);
        }
        if let Some(e) = layer.root
            && let Ok(at) =
                camera.world_to_viewport(eye, snapshot.ground(snapshot.actors[seat].at, 1.75))
        {
            let half = w / 2. * dot / 100. * size.y;
            let x = at.x.clamp(half, (size.x - half).max(half));
            draw.commands.entity(e).insert(Node {
                position_type: PositionType::Absolute,
                left: px(x),
                top: px(at.y),
                width: px(0),
                height: px(0),
                ..default()
            });
        }
    }

    // Pages of the menu.
    let dot = 100. / 288. * (aspect / 1.72).min(1.);
    let wanted = match (page, s.error) {
        (None, None) => String::new(),
        _ => format!(
            "{:?}{:?}{:?}{:?}{:?}{:?}{:?}{}{dot}",
            s.pages,
            s.settings,
            s.input,
            s.roles,
            (s.error, s.binding, s.rejected),
            (r.wins, r.minutes, r.fuse, r.shrink, r.eggs),
            s.score,
            s.chosen_map(),
        ),
    };
    if layers[6].stale(&mut draw, wanted) {
        let sheet = draw.sheet(dot, 5);
        layers[6].root = Some(sheet.root);
        if let Some(page) = page {
            draw_page(&mut draw, sheet, &s, page)
        }
        if let Some(problem) = s.error {
            draw.text(sheet, &s.language[problem], 0., 134., 7., RED, Side::Middle);
        }
    }
    if s.debug && board {
        // Kept apart: only for tuning, and drawn anew with every tick.
        annotate(&mut draw, &s, &snapshot, camera, eye, size);
    }
}

fn coins(draw: &mut Draw, sheet: Sheet, x: f32, y: f32, won: u32, of: u32, side: Side) {
    let w = of as f32 * 9. - 2.;
    let x = if side == Side::Middle { x - w / 2. } else { x };
    for i in 0..of {
        draw.sign(sheet, Sign::Coin(i < won), x + 9. * i as f32, y, 1.);
    }
}
/// One value with its picture.
#[allow(clippy::too_many_arguments)]
fn stat(draw: &mut Draw, sheet: Sheet, i: usize, x: f32, y: f32, right: f32, b: Bag, s: &Session) {
    let names = ["item_bomb", "item_fire", "item_speed", "pod"];
    draw.icon(sheet, names[i], x, y, 18.);
    let mut e = None;
    match i {
        0 => {
            let ink = if b.free > 0 { CREAM } else { DIM };
            let v = format!("{}/{}", b.free, b.bombs);
            e = Some(draw.number(sheet, &v, right, y + 2.5, 1.5, ink, Side::Right));
        }
        1 => {
            let v = b.fire.to_string();
            e = Some(draw.number(sheet, &v, right, y + 2.5, 1.5, CREAM, Side::Right));
        }
        _ => {
            let (n, of) = if i == 2 {
                (b.speed as u32, s.world.rules.speed_limit as u32)
            } else {
                (b.quick, s.world.rules.quick)
            };
            for k in 0..of.min(5) {
                let x = right - 7. * (of.min(5) - k) as f32 + 1.;
                let pip = draw.sign(sheet, Sign::Pip(k < n), x, y + 6., 1.2);
                if k + 1 == n {
                    e = Some(pip);
                }
            }
        }
    }
    if let Some(e) = e {
        draw.commands.entity(e).insert(gifts::Figure(b.seat, i));
    }
}
fn face(draw: &mut Draw, sheet: Sheet, role: usize, x: f32, y: f32, size: f32, alive: bool) {
    draw.board(sheet, Board::Niche(role), x, y, size, size);
    let image = draw.skin.icon(&mut draw.images, FACES[role % 2]);
    let e = draw.picture(sheet, image.clone(), x + 1., y + 1., size - 2., size - 2.);
    if !alive {
        let mut node = ImageNode::new(image);
        node.color = Color::srgb(0.5, 0.52, 0.55);
        draw.commands.entity(e).insert(node);
    }
}
/// Half-screen coordinates in 24ths of a cell, including the outer wall.
pub(crate) fn side_center(columns: i32, half_screen: f32) -> f32 {
    let edge = (columns + 2) as f32 * 12.;
    edge + ((half_screen - edge) * 0.5).min(44.)
}
/// Beside the field, around x.
fn tall(draw: &mut Draw, sheet: Sheet, s: &Session, x: f32, b: Bag) {
    draw.board(sheet, Board::Gauge, x - 34., -86., 68., 172.);
    face(draw, sheet, b.role, x - 24., -79., 48., b.alive);
    let ink = ROLES[b.role % 2];
    draw.text(
        sheet,
        &s.characters[b.role],
        x,
        -23.,
        9.5,
        ink,
        Side::Middle,
    );
    coins(
        draw,
        sheet,
        x,
        -13.,
        b.won,
        s.world.rules.wins,
        Side::Middle,
    );
    for i in 0..4 {
        let y = 0. + 20. * i as f32;
        stat(draw, sheet, i, x - 28., y, x + 28., b, s);
    }
}
/// Above the field on narrow screens, around x, from the height y.
fn flat(draw: &mut Draw, sheet: Sheet, s: &Session, x: f32, y: f32, b: Bag) {
    let (left, top) = (x - 80., y - 26.);
    draw.board(sheet, Board::Gauge, left, top, 160., 54.);
    face(draw, sheet, b.role, left + 6., top + 6., 42., b.alive);
    let ink = ROLES[b.role % 2];
    draw.text(
        sheet,
        &s.characters[b.role],
        left + 54.,
        top + 12.,
        8.,
        ink,
        Side::Left,
    );
    coins(
        draw,
        sheet,
        left + 110.,
        top + 8.5,
        b.won,
        s.world.rules.wins,
        Side::Left,
    );
    for i in 0..4 {
        let at = (
            left + 52. + 54. * (i % 2) as f32,
            top + 18. + 16. * (i / 2) as f32,
        );
        stat(draw, sheet, i, at.0, at.1, at.0 + 49., b, s);
    }
}

fn value(s: &Session, row: Row) -> Option<Value> {
    let t = &s.language;
    let r = &s.world.rules;
    let o = &s.settings;
    let switch = |on: bool| plain(&t[if on { "on" } else { "off" }]);
    match row {
        Row::Control(i) => match s.input[i] {
            0 => plain(&t["keyboard"]),
            n if s.bots[n - 1].name == "Basic" => plain(&t["basic"]),
            n => plain(&s.bots[n - 1].name),
        },
        Row::Role(i) => {
            let role = s.roles[i];
            Some(Value::Text(s.characters[role].clone(), ROLES[role % 2]))
        }
        Row::Wins => plain(r.wins.to_string()),
        Row::Minutes if r.minutes == 0 => plain(&t["unlimited"]),
        Row::Minutes => plain(format!("{} {}", r.minutes, t["minutes"])),
        Row::Fuse => {
            let v = r.fuse as f32 / r.tick_rate as f32;
            plain(format!("{v} {}", t["seconds"]))
        }
        Row::Shrink if r.shrink && r.minutes == 0 => plain(&t["shrink_untimed"]),
        Row::Shrink => switch(r.shrink),
        Row::Eggs => switch(r.eggs),
        // A map without a label goes by the name of its file.
        Row::Map => plain(map_name(s, s.chosen_map())),
        Row::Volume => Some(Value::Steps(o.volume)),
        Row::Music => Some(Value::Steps(o.music)),
        Row::Effects => Some(Value::Steps(o.effects)),
        Row::Language => plain(&t["language_name"]),
        Row::Fullscreen => switch(o.fullscreen),
        Row::Shake => switch(o.shake),
        Row::Quality => {
            let names = t["qualities"].split('|').nth(o.quality as usize);
            plain(names.unwrap_or_default())
        }
        _ => None,
    }
}
fn label(s: &Session, row: Row) -> &str {
    let key = match row {
        Row::Start => "play",
        Row::Options => "options",
        Row::Help => "help",
        Row::Quit => "quit",
        Row::Control(_) => "control",
        Row::Role(_) => "role",
        Row::Wins => "wins",
        Row::Minutes => "time",
        Row::Fuse => "fuse",
        Row::Shrink => "shrink",
        Row::Eggs => "eggs",
        Row::Map => "map",
        Row::Begin if s.thorns_at_start() => "adjust_shrink",
        Row::Begin => "begin",
        Row::Volume => "volume",
        Row::Music => "music",
        Row::Effects => "effects",
        Row::Fullscreen => "fullscreen",
        Row::Shake => "shake",
        Row::Quality => "quality",
        Row::Language => "language",
        Row::Bindings | Row::Bind(_) => "bindings",
        Row::Defaults => "defaults",
        Row::Back => "back",
        Row::Resume => "resume",
        Row::Leave => "leave",
        Row::Again if s.playback => "watchagain",
        Row::Again => "again",
        Row::Change => "change",
        Row::Home => "home",
    };
    &s.language[key]
}

fn map_name<'a>(s: &'a Session, id: &'a str) -> &'a str {
    s.language
        .get(&format!("map_{id}"))
        .map(String::as_str)
        .unwrap_or(id)
}
fn map_picture(draw: &mut Draw, sheet: Sheet, s: &Session, id: &str, x: f32, y: f32, w: f32) {
    if id == "random" {
        // A little stack of the available photographs.
        for (i, name) in s.maps.iter().rev().take(3).enumerate() {
            let img = draw.skin.icon(&mut draw.images, &format!("map_{name}"));
            let k = i as f32;
            let u = x - w * (0.5 - 0.153 * k);
            let v = y - w * (0.357 - 0.11 * k);
            draw.board(sheet, Board::Cap, u, v, w * 0.694, w * 0.494);
            draw.picture(sheet, img, u + 2., v + 2., w * 0.694 - 4., w * 0.494 - 5.);
        }
        draw.board(
            sheet,
            Board::Note,
            x - w * 0.155,
            y - w * 0.18,
            w * 0.31,
            w * 0.36,
        );
        draw.text(sheet, "?", x, y, w * 0.29, GOLD, Side::Middle);
    } else {
        let image = draw.skin.icon(&mut draw.images, &format!("map_{id}"));
        draw.picture(sheet, image, x - w * 0.5, y - w * 0.357, w, w * 0.714);
    }
}
fn map_blurb(
    draw: &mut Draw,
    sheet: Sheet,
    s: &Session,
    id: &str,
    at: Vec2,
    width: f32,
    base: f32,
) {
    let Some(lines) = s.language.get(&format!("blurb_{id}")) else {
        return;
    };
    let n = lines.split('|').count() as f32;
    for (i, line) in lines.split('|').enumerate() {
        let units: f32 = line
            .chars()
            .map(|ch| if ch.is_ascii() { 0.57 } else { 1. })
            .sum();
        let size = base.min(width / units.max(1.));
        draw.text(
            sheet,
            line,
            at.x,
            at.y + (i as f32 + 0.5 - n * 0.5) * base * 1.34,
            size,
            IVORY,
            Side::Middle,
        );
    }
}
fn gallery(draw: &mut Draw, sheet: Sheet, s: &Session) {
    let n = s.maps.len() + 1;
    let at = s.pages.last().unwrap().1;
    draw.board(sheet, Board::Wood, -62., -127., 124., 26.);
    draw.text(
        sheet,
        &s.language["choose_map"],
        0.,
        -114.,
        12.,
        CREAM,
        Side::Middle,
    );
    for offset in [-1isize, 1, 0] {
        if n <= 2 && offset < 0 || n == 1 && offset != 0 {
            continue;
        }
        let index = (at as isize + offset).rem_euclid(n as isize) as usize;
        let id = s.maps.get(index).map(String::as_str).unwrap_or("random");
        let x = offset as f32 * 165.;
        let active = offset == 0;
        let w = if active { 168. } else { 138. };
        let h = if active { 190. } else { 152. };
        draw.board(sheet, Board::Gauge, x - w / 2., -h / 2., w, h);
        let top = 10. - h / 2.;
        let preview = w - 18.;
        map_picture(draw, sheet, s, id, x, top + preview * 0.357, preview);
        let y = top + preview * 0.714 + 14.;
        if active {
            draw.board(sheet, Board::Bar, x - w / 2. + 9., y - 10., w - 18., 20.);
            draw.sign(sheet, Sign::Arrow(false), x - w / 2. + 16., y - 3.5, 1.);
            draw.sign(sheet, Sign::Arrow(true), x + w / 2. - 22., y - 3.5, 1.);
        }
        draw.text(
            sheet,
            map_name(s, id),
            x,
            y,
            if active { 11. } else { 8.5 },
            if active { DARK } else { GOLD },
            Side::Middle,
        );
        map_blurb(
            draw,
            sheet,
            s,
            id,
            Vec2::new(x, y + if active { 30. } else { 21. }),
            w - 18.,
            if active { 8. } else { 6.8 },
        );
    }
    draw.text(
        sheet,
        &format!("{} / {n}", at + 1),
        0.,
        108.,
        8.,
        CREAM,
        Side::Middle,
    );
    draw.text(
        sheet,
        &s.language["browse_maps"],
        0.,
        128.,
        7.,
        IVORY,
        Side::Middle,
    );
}
fn draw_page(draw: &mut Draw, sheet: Sheet, s: &Session, page: Page) {
    let t = &s.language;
    let chosen = s.row();
    let rows = s.rows(page);
    let place = |draw: &mut Draw, row: Row, x: f32, y: f32, w: f32| {
        draw.row(
            sheet,
            label(s, row),
            value(s, row),
            x,
            y,
            w,
            chosen == Some(row),
        );
    };
    let warning = page == Page::Setup && s.thorns_at_start();
    let hint = if warning {
        "shrink_warning"
    } else if matches!(page, Page::Title | Page::Pause | Page::Result) {
        "hinttitle"
    } else {
        "hint"
    };
    if !matches!(page, Page::Help | Page::Maps | Page::Bindings) {
        let w = (draw.letters.width(&t[hint]) * 7.2 + 18.).min(378.);
        draw.board(sheet, Board::Note, -w * 0.5, 125., w, 16.);
        let ink = if warning { GOLD } else { IVORY };
        draw.text(sheet, &t[hint], 0., 133., 7.2, ink, Side::Middle);
    }
    match page {
        Page::Title => {
            draw.board(sheet, Board::Slate, -64., 30., 128., 92.);
            for (i, &row) in rows.iter().enumerate() {
                place(draw, row, 0., 46. + 20. * i as f32, 112.);
            }
        }
        Page::Setup => {
            draw.board(sheet, Board::Wood, -56., -132., 112., 26.);
            draw.text(sheet, &t["setup"], 0., -118.5, 13., CREAM, Side::Middle);
            let sides: Vec<_> = t["side"].split('|').collect();
            for seat in 0..s.input.len() {
                let x = if seat % 2 == 0 { -168. } else { 168. };
                draw.board(sheet, Board::Slate, x - 74., -62., 148., 74.);
                let ink = ROLES[s.roles[seat] % 2];
                let name = sides.get(seat).copied().unwrap_or_default();
                draw.text(sheet, name, x, -48., 9., ink, Side::Middle);
                place(draw, Row::Control(seat), x, -27., 134.);
                place(draw, Row::Role(seat), x, -8., 134.);
            }
            draw.board(sheet, Board::Slate, -90., -96., 180., 218.);
            for (i, row) in [
                Row::Wins,
                Row::Minutes,
                Row::Fuse,
                Row::Shrink,
                Row::Eggs,
                Row::Map,
            ]
            .into_iter()
            .enumerate()
            {
                place(draw, row, 0., -82. + 17.5 * i as f32, 164.);
            }
            let id = s.chosen_map();
            map_picture(draw, sheet, s, id, -47., 40., 62.);
            map_blurb(draw, sheet, s, id, Vec2::new(35., 33.), 86., 6.6);
            draw.text(sheet, &t["see_maps"], 35., 54., 6.4, GOLD, Side::Middle);
            place(draw, Row::Begin, 0., 80., 120.);
            place(draw, Row::Back, 0., 103., 120.);
        }
        Page::Maps => gallery(draw, sheet, s),
        Page::Bindings => bindings_page(draw, sheet, s),
        Page::Options => {
            draw.board(sheet, Board::Slate, -112., -112., 224., 222.);
            draw.board(sheet, Board::Wood, -50., -128., 100., 26.);
            draw.text(sheet, &t["options"], 0., -114.5, 13., CREAM, Side::Middle);
            for (i, &row) in rows.iter().enumerate() {
                let gap = if row == Row::Back { 6. } else { 0. };
                place(draw, row, 0., -86. + 21. * i as f32 + gap, 200.);
            }
        }
        Page::Help => help(draw, sheet, s),
        Page::Pause => {
            draw.board(sheet, Board::Slate, -74., -74., 148., 137.);
            draw.board(sheet, Board::Wood, -40., -89., 80., 26.);
            draw.text(sheet, &t["paused"], 0., -75.5, 13., CREAM, Side::Middle);
            let round = t["round"].replace("{}", &(s.round() + 1).to_string());
            draw.text(
                sheet,
                &format!("{round}   {} : {}", s.score[0], s.score[1]),
                0.,
                -53.,
                8.8,
                GOLD,
                Side::Middle,
            );
            for (i, &row) in rows.iter().enumerate() {
                place(draw, row, 0., -32. + 22. * i as f32, 124.);
            }
        }
        Page::Result => result(draw, sheet, s, &rows, chosen),
    }
}
fn result(draw: &mut Draw, sheet: Sheet, s: &Session, rows: &[Row], chosen: Option<Row>) {
    let t = &s.language;
    const X: f32 = 116.;
    draw.board(sheet, Board::Slate, X - 112., -56., 224., 184.);
    for seat in 0..s.input.len().min(2) {
        let (x, role) = (if seat == 0 { X - 100. } else { X + 62. }, s.roles[seat]);
        face(draw, sheet, role, x, -48., 38., s.winner != Some(1 - seat));
        let side = if seat == 0 { Side::Left } else { Side::Right };
        let at = if seat == 0 { X - 54. } else { X + 54. };
        let ink = if s.winner == Some(seat) { GOLD } else { CREAM };
        draw.number(sheet, &s.score[seat].to_string(), at, -45., 3.6, ink, side);
    }
    draw.number(sheet, ":", X, -40., 2.6, DIM, Side::Middle);
    type Field = fn(&Tally) -> u32;
    let list: [(&str, Field); 6] = [
        ("charges", |v| v.charges),
        ("boxes", |v| v.boxes),
        ("pickups", |v| v.pickups),
        ("kicks", |v| v.kicks),
        ("throws", |v| v.throws),
        ("chain", |v| v.chain),
    ];
    for (i, (name, get)) in list.into_iter().enumerate() {
        let y = -3. + 11.8 * i as f32;
        draw.text(sheet, &t[name], X, y, 7.5, IVORY, Side::Middle);
        for (seat, side) in [(0, Side::Left), (1, Side::Right)] {
            let x = if seat == 0 { X - 90. } else { X + 90. };
            let n = s.tally.get(seat).map_or(0, get);
            draw.number(sheet, &n.to_string(), x, y - 4.5, 1., CREAM, side);
        }
    }
    for (i, &row) in rows.iter().enumerate() {
        let y = 74. + 19. * i as f32;
        draw.row(sheet, label(s, row), None, X, y, 130., chosen == Some(row));
    }
}
fn bindings_page(draw: &mut Draw, sheet: Sheet, s: &Session) {
    let t = &s.language;
    draw.board(sheet, Board::Wood, -65., -136., 130., 26.);
    draw.text(sheet, &t["bindings"], 0., -122., 12., CREAM, Side::Middle);
    for (side, x) in [-100., 100.].into_iter().enumerate() {
        draw.board(sheet, Board::Slate, x - 94., -99., 188., 145.);
        let color = ROLES[s.roles[side] % 2];
        draw.text(
            sheet,
            &t[if side == 0 { "keysleft" } else { "keysright" }],
            x,
            -84.,
            10.,
            color,
            Side::Middle,
        );
        for (action, title) in t["actions"].split('|').enumerate() {
            let key = side * 5 + action;
            let y = -60. + action as f32 * 22.;
            let chosen = s.row() == Some(Row::Bind(key));
            if chosen {
                draw.board(sheet, Board::Bar, x - 83., y - 9.5, 166., 19.);
            }
            draw.text(
                sheet,
                title,
                x - 65.,
                y,
                8.8,
                if chosen { DARK } else { IVORY },
                Side::Left,
            );
            draw.board(
                sheet,
                Board::Niche(s.roles[side]),
                x + 2.,
                y - 8.5,
                69.,
                17.,
            );
            let cap = if s.binding == Some(key) {
                &t[if s.rejected {
                    "bind_blocked"
                } else {
                    "bind_wait"
                }]
            } else {
                s.key_name(key)
            };
            let ink = if chosen && s.rejected {
                [255, 225, 110]
            } else {
                CREAM
            };
            draw.text(
                sheet,
                cap,
                x + 36.,
                y,
                draw.letters.fit(cap, 8., 63.),
                ink,
                Side::Middle,
            );
        }
    }
    draw.board(sheet, Board::Slate, -107., 52., 214., 63.);
    for (row, key, y) in [(Row::Defaults, "defaults", 72.), (Row::Back, "back", 94.)] {
        draw.row(sheet, &t[key], None, 0., y, 190., s.row() == Some(row));
    }
    let hint = if s.rejected {
        "bind_invalid"
    } else if s.binding.is_some() {
        "bind_prompt"
    } else {
        "bind_hint"
    };
    draw.board(sheet, Board::Note, -188., 120., 376., 19.);
    draw.text(
        sheet,
        &t[hint],
        0.,
        129.,
        draw.letters.fit(&t[hint], 8.4, 360.),
        if s.binding.is_some() { GOLD } else { IVORY },
        Side::Middle,
    );
}

fn help(draw: &mut Draw, sheet: Sheet, s: &Session) {
    let t = &s.language;
    draw.board(sheet, Board::Slate, -196., -126., 392., 260.);
    draw.board(sheet, Board::Wood, -58., -138., 116., 26.);
    draw.text(sheet, &t["help"], 0., -124.5, 13., CREAM, Side::Middle);
    for (index, (x, title)) in [(-104., "keysleft"), (104., "keysright")]
        .into_iter()
        .enumerate()
    {
        let ink = ROLES[s.roles[index] % 2];
        draw.text(sheet, &t[title], x, -98., 9., ink, Side::Middle);
        let spots = [(0., 0.), (-34., 19.), (0., 19.), (34., 19.)];
        for (action, (i, j)) in spots.into_iter().enumerate() {
            let (a, b) = (x - 34. + i, -85. + j);
            let key = s.key_name(5 * index + action);
            draw.board(sheet, Board::Cap, a - 16., b, 32., 18.);
            draw.text(
                sheet,
                key,
                a,
                b + 7.5,
                draw.letters.fit(key, 8.5, 28.),
                DARK,
                Side::Middle,
            );
        }
        draw.text(sheet, &t["move"], x - 34., -40., 7., IVORY, Side::Middle);
        draw.board(sheet, Board::Cap, x + 26., -75., 56., 18.);
        draw.text(
            sheet,
            s.key_name(index * 5 + 4),
            x + 54.,
            -67.5,
            8.,
            DARK,
            Side::Middle,
        );
        draw.text(sheet, &t["bomb"], x + 54., -48., 7., IVORY, Side::Middle);
    }
    draw.text(sheet, &t["keysone"], 0., -27., 7.2, IVORY, Side::Middle);
    let lines = [
        ("bomb", "helpplace"),
        ("pod", "helpquick"),
        ("kick", "helpkick"),
        ("throw", "helpthrow"),
        ("egg", "helpegg"),
    ];
    for (i, (icon, key)) in lines.into_iter().enumerate() {
        let y = -10. + 18. * i as f32;
        draw.icon(sheet, icon, -181., y - 8.5, 17.);
        draw.text(
            sheet,
            &t[key],
            -156.,
            y,
            draw.letters.fit(&t[key], 7.6, 336.),
            CREAM,
            Side::Left,
        );
    }
    let items = [
        ("item_bomb", "itembomb"),
        ("item_fire", "itemfire"),
        ("item_speed", "itemspeed"),
    ];
    for (i, (icon, key)) in items.into_iter().enumerate() {
        let x = -150. + 118. * i as f32;
        draw.icon(sheet, icon, x, 73., 24.);
        draw.text(sheet, &t[key], x + 28., 85., 8., CREAM, Side::Left);
    }
    draw.text(
        sheet,
        &t["other"],
        0.,
        105.,
        draw.letters.fit(&t["other"], 7.5, 370.),
        IVORY,
        Side::Middle,
    );
    draw.row(sheet, &t["back"], None, 0., 121., 90., true);
}

/// Coordinates and the ticks until each cell burns.
#[derive(Component)]
pub struct Scribble;
fn annotate(
    draw: &mut Draw,
    s: &Session,
    snapshot: &Snapshot,
    camera: &Camera,
    eye: &GlobalTransform,
    size: Vec2,
) {
    let forecast = s.world.forecast();
    let [w, h] = snapshot.size;
    for y in 0..h {
        for x in 0..w {
            let Ok(at) = camera.world_to_viewport(eye, snapshot.tile([x, y], 0.7)) else {
                continue;
            };
            let delay = forecast[(y * w + x) as usize].map_or("-".into(), |n| n.to_string());
            let e = (
                Text::new(format!("{x},{y}\n{delay}")),
                TextFont {
                    font: draw.letters.font.clone().into(),
                    weight: draw.letters.weight,
                    font_size: FontSize::Vh(1.4),
                    ..default()
                },
                Node {
                    position_type: PositionType::Absolute,
                    left: px(at.x - size.y * 0.02),
                    top: px(at.y - size.y * 0.02),
                    ..default()
                },
                UiTargetCamera(draw.view.camera),
                Scribble,
            );
            draw.commands.spawn(e);
        }
    }
}
pub fn erase(mut commands: Commands, old: Query<Entity, With<Scribble>>) {
    for e in &old {
        commands.entity(e).despawn()
    }
}
pub fn pop(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut nodes: Query<(Entity, &mut Pop, &mut UiTransform)>,
) {
    for (e, mut pop, mut place) in &mut nodes {
        pop.0 += time.delta_secs();
        let t = pop.0 / 0.32;
        place.scale = Vec2::splat(1. + pop.1 * (1. - t).max(0.).powi(2));
        if t >= 1. {
            commands.entity(e).remove::<Pop>();
        }
    }
}
