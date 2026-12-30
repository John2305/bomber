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

fn seat_number(s: &Session, seat: usize) -> String {
    if let Some((_, id)) = s.league.entrant(seat) {
        return format!("#{}", id + 1);
    }
    s.language["player"].replace("{}", &(seat + 1).to_string())
}
mod arena;
pub(crate) mod guide;

fn controller(s: &Session, seat: usize) -> &str {
    if let Some((name, _)) = s.league.entrant(seat) {
        return if name == "Basic" {
            &s.language["basic"]
        } else {
            name
        };
    }
    if s.playback {
        return &s.language["replay"];
    }
    match s.input[seat].checked_sub(1).and_then(|idx| s.bots.get(idx)) {
        Some(bot) if bot.name == "Basic" => &s.language["basic"],
        Some(bot) => &bot.name,
        None if s.pad_lost() == Some(seat) => &s.language["pad_missing"],
        None if let Some(port) = s.pad_for(seat) => {
            &s.language[["pad1", "pad2", "pad3", "pad4"][port]]
        }
        None => &s.language["keyboard"],
    }
}
fn operator(s: &Session, seat: usize) -> String {
    format!("{} {}", seat_number(s, seat), controller(s, seat))
}
fn key_strip(s: &Session, seat: usize) -> String {
    if s.pad_for(seat).is_some() {
        return format!(
            "{}   +   {}",
            s.language["pad_stick"], s.language["pad_shot"]
        );
    }
    let mut keys = (0..4)
        .map(|i| s.key_name(5 * seat + i))
        .collect::<Vec<_>>()
        .join(" ");
    keys.push_str("   +   ");
    keys.push_str(s.key_name(5 * seat + 4));
    keys
}
fn fuse(s: &Session) -> String {
    let r = &s.world.rules;
    let seconds = r.fuse as f32 / r.tick_rate as f32;
    format!("{seconds} {}", s.language["seconds"])
}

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
/// Keep the direction at contact even if the kicker turns straight away.
#[derive(Clone, Copy)]
pub(crate) struct Strike {
    round: u64,
    shell: u64,
    dir: bomber_core::Dir,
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
    /// Keep the charge visible when both runners cross on the open roof.
    /// Fade in over the real bomb, never at a predicted landing or on a runner.
    #[allow(clippy::too_many_arguments)]
    fn underfoot(
        &mut self,
        pool: &mut Vec<Entity>,
        strikes: &[Option<Strike>],
        snapshot: &Snapshot,
        camera: &Camera,
        eye: &GlobalTransform,
        cell: f32,
        enabled: bool,
    ) {
        use crate::view::Flight;
        let mut n = 0;
        if enabled {
            let mut mark = |p: Vec2, size: Vec2, name: &str, tint: Color| {
                let node = Node {
                    position_type: PositionType::Absolute,
                    left: px(p.x - size.x * 0.5),
                    top: px(p.y - size.y * 0.5),
                    width: px(size.x),
                    height: px(size.y),
                    ..default()
                };
                let mut image = ImageNode::new(self.skin.icon(&mut self.images, name));
                image.color = tint;
                if n == pool.len() {
                    pool.push(
                        self.commands
                            .spawn((UiTargetCamera(self.view.camera), GlobalZIndex(0)))
                            .id(),
                    );
                }
                self.commands.entity(pool[n]).insert((node, image));
                n += 1;
            };
            // A short stroke runs from the kicking foot toward the shell.
            // The shell may have been placed by the other player.
            let kicking = || {
                snapshot.actors.iter().filter_map(|a| {
                    let (bomber_core::Deed::Kick, age) = a.deed? else {
                        return None;
                    };
                    let strike = strikes.get(a.seat).copied().flatten()?;
                    (age < 0.20
                        && a.stance != bomber_core::Stance::Dead
                        && strike.round == snapshot.round)
                        .then_some((a, strike, age))
                })
            };
            for (a, strike, age) in kicking() {
                use bomber_core::Dir;
                let name = match strike.dir {
                    Dir::Left => "kick_left",
                    Dir::Right => "kick_right",
                    Dir::Up => "kick_up",
                    Dir::Down => "kick_down",
                    Dir::Stay => continue,
                };
                let [x, y] = strike.dir.offset([0, 0], 1);
                let way = Vec2::new(x as f32, y as f32);
                let t = (age / 0.12).clamp(0., 1.);
                let at = a.at + way * (0.27 + 0.32 * t);
                if let Ok(p) = camera.world_to_viewport(eye, snapshot.ground(at, 0.21)) {
                    let alpha = ((0.20 - age) / 0.10).min(1.);
                    mark(
                        p,
                        Vec2::splat(cell * (0.72 + 0.20 * t)),
                        name,
                        color(ROLES[a.role % 2]).with_alpha(alpha),
                    );
                }
            }
            for b in &snapshot.bombs {
                if matches!(b.flight, Flight::Air { .. }) {
                    continue;
                }
                let opacity = snapshot
                    .actors
                    .iter()
                    .filter(|a| a.stance != bomber_core::Stance::Dead)
                    .map(|a| {
                        // A body below the charge covers slightly more of it.
                        let p = a.at - b.at;
                        let distance = Vec2::new(p.x, (p.y - 0.14) * 0.88).length();
                        ((0.59 - distance) / 0.27).clamp(0., 1.)
                    })
                    .fold(0., f32::max);
                let rolling = matches!(b.flight, Flight::Slide { .. });
                if !rolling && opacity == 0. {
                    continue;
                }
                let Ok(p) = camera.world_to_viewport(eye, snapshot.ground(b.at, 0.34)) else {
                    continue;
                };
                if opacity > 0. {
                    let name = if b.quick { "pod" } else { "bomb" };
                    let hot = !b.quick && (b.triggered || b.left < 0.35);
                    let green = if hot { 0.64 } else { 1. };
                    mark(
                        p - Vec2::Y * (0.048 * cell),
                        Vec2::splat(cell * 0.80),
                        name,
                        Color::srgba(1., green, green, opacity * 0.84),
                    );
                }
                if rolling {
                    let diameter = if b.quick { 0.74 } else { 0.82 };
                    let rim = kicking()
                        .find(|(_, strike, _)| strike.shell == b.id)
                        .map_or(Color::srgba(0.84, 0.97, 1., 0.87), |(a, _, _)| {
                            color(ROLES[a.role % 2])
                        });
                    mark(p, Vec2::splat(cell * diameter), "roll_rim", rim);
                }
            }
        }
        for e in pool.drain(n..) {
            self.commands.entity(e).despawn();
        }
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
                self.number(
                    s,
                    &n.to_string(),
                    right - 66.,
                    y - 4.5,
                    1.,
                    ink,
                    Side::Right,
                );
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
    duel: Option<Progress>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct Progress {
    left: bool,
    score: u32,
    revive: u32,
    shield: u32,
}

impl Progress {
    fn status(self, s: &Session) -> Option<String> {
        if !matches!(s.phase, Phase::Play) {
            return None;
        }
        if self.revive > 0 {
            Some(format!("{}  {}", s.language["return_in"], self.revive))
        } else if self.shield > 0 {
            Some(format!(
                "{}  {:.1}",
                s.language["shield"],
                self.shield as f32 / 2.
            ))
        } else {
            None
        }
    }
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
        duel: s.world.duel.as_ref().map(|o| Progress {
            left: o.home[seat][0] < r.width / 2,
            score: o.score[seat],
            revive: o.respawn[seat].div_ceil(r.tick_rate),
            shield: (o.shield[seat] * 2).div_ceil(r.tick_rate),
        }),
    }
}

/// Distance from the top in 24ths of a tile. The clock hands this spot to
/// the countdown and the start signal without moving the camera.
pub(crate) fn signal_y(aspect: f32) -> f32 {
    if beside(aspect) { 13. } else { 30. }
}

#[allow(clippy::too_many_arguments)]
pub fn draw(
    mut draw: Draw,
    s: Res<Session>,
    snapshot: Res<Snapshot>,
    time: Res<Time<Real>>,
    camera: Query<(&Camera, &GlobalTransform)>,
    mut lens: ResMut<Lens>,
    mut layers: Local<[Layer; 11]>,
    mut fade: Local<Option<(u64, bool)>>,
    mut charges: Local<Vec<Entity>>,
    mut strikes: Local<[Option<Strike>; 2]>,
    mut events: MessageReader<crate::view::Happening>,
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

    // Keep the entire first beat visible, even on a rematch.
    let scene = (snapshot.round, page == Some(Page::Result));
    if fade.replace(scene).is_some_and(|last| last != scene) {
        lens.dark = match snapshot.phase {
            Phase::Loading | Phase::Ready => 0.,
            _ => 1.,
        };
    }
    let dt = time.delta_secs().min(0.05);
    let (dark, gray) = if s.paused { (0.5, 0.75) } else { (0., 0.) };
    let k = 1. - (-9. * dt).exp();
    lens.dark += (dark - lens.dark) * k;
    lens.gray += (gray - lens.gray) * k;

    for h in events.read() {
        let e = &h.event;
        if e.kind == bomber_core::EventKind::Kick
            && let (Some(seat), Some(shell), Some(dir)) = (e.seat, e.id, e.dir)
            && let Some(slot) = strikes.get_mut(seat)
        {
            *slot = Some(Strike {
                round: h.round,
                shell,
                dir,
            });
        }
    }
    draw.underfoot(
        &mut charges,
        &strikes[..],
        &snapshot,
        camera,
        eye,
        size.y * 24. / dots,
        snapshot.phase == Phase::Play && page.is_none() && s.theme_id() == "rooftops",
    );

    // Both sides.
    for seat in 0..2.min(s.input.len()) {
        let b = bag(&s, seat);
        let wanted = if board && !s.league.active() {
            format!(
                "{b:?}{}{dots}{aspect}{:?}",
                s.world.rules.wins,
                (
                    snapshot.size,
                    s.settings.language,
                    s.input[seat],
                    (s.pad_for(seat), s.pad_lost() == Some(seat)),
                    s.playback,
                    s.world.rules.fuse,
                    s.world.rules.tick_rate
                )
            )
        } else {
            String::new()
        };
        if layers[seat].stale(&mut draw, wanted) {
            let sheet = draw.sheet(100. / dots, 1);
            layers[seat].root = Some(sheet.root);
            let wide = dots * aspect / 2.;
            // Keep the score on the starting side after a respawn.
            let left = b.duel.map_or(seat % 2 == 0, |p| p.left);
            if beside(aspect) {
                let x = side_center(snapshot.size[0], wide);
                let x = if left { -x } else { x };
                tall(&mut draw, sheet, &s, x, b);
            } else {
                let x = wide - 84.;
                let x = if left { -x } else { x };
                flat(&mut draw, sheet, &s, x, -dots / 2. + 30., b);
            }
        }
    }

    arena::sides(
        &mut draw,
        &s,
        &mut layers[10],
        dots,
        aspect,
        snapshot.size[0],
    );
    // The time.
    let r = &s.world.rules;
    let secs = s.ticks_left().div_ceil(r.tick_rate);
    let overtime = s.world.duel.is_some_and(|d| d.overtime);
    let clock = if r.minutes == 0 {
        "∞".to_owned()
    } else {
        format!("{}:{:02}", secs / 60, secs % 60)
    };
    let hurry = r.minutes > 0 && secs <= 30;
    let signal = board && s.start_signal() && page.is_none();
    let wanted = if signal {
        format!("signal{dots}{}", beside(aspect))
    } else if board {
        format!(
            "{clock}{dots}{overtime}{}{}{}{:?}",
            s.speed,
            s.playback,
            beside(aspect),
            s.settings.language
        )
    } else {
        String::new()
    };
    let redraw = layers[2].stale(&mut draw, wanted);
    if redraw && signal {
        let sheet = draw.sheet(100. / dots, 1);
        layers[2].root = Some(sheet.root);
        draw.board(
            sheet,
            Board::Wood,
            -32.,
            -dots / 2. + signal_y(aspect) - 12.,
            64.,
            24.,
        );
    } else if redraw {
        let sheet = draw.sheet(100. / dots, 1);
        layers[2].root = Some(sheet.root);
        let top = -dots / 2. + if beside(aspect) { 1. } else { 8. };
        let face = if hurry { Board::Slate } else { Board::Wood };
        draw.board(sheet, face, -32., top, 64., 21.);
        if overtime && beside(aspect) {
            let label = &s.language["overtime"];
            draw.board(sheet, Board::Bar, -109., top + 1., 74., 19.);
            draw.text(
                sheet,
                label,
                -72.,
                top + 10.5,
                draw.letters.fit(label, 10., 69.),
                DARK,
                Side::Middle,
            );
        } else if hurry && secs >= 29 && beside(aspect) {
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
        if overtime && !beside(aspect) {
            notes.push(s.language["overtime"].clone());
        }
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
            let round = if r.duel {
                s.language["duel"].clone()
            } else {
                s.language["round"].replace("{}", &(s.round() + 1).to_string())
            };
            if crate::sound::point(&s) {
                format!("{} · {round}", s.language["matchpoint"])
            } else {
                round
            }
        }
        Phase::Break if page.is_none() => {
            format!(
                "{} : {}     {}",
                s.score[0],
                s.score[1],
                s.pad_hint("skip", "pad_skip")
            )
        }
        _ => String::new(),
    };
    let wanted = if line.is_empty() {
        line.clone()
    } else {
        format!(
            "{line}{dots}{aspect}{}{}{:?}",
            s.serial,
            s.map,
            (s.settings.language, s.using_pad())
        )
    };
    if layers[3].stale(&mut draw, wanted) {
        let sheet = draw.sheet(100. / dots, 2);
        layers[3].root = Some(sheet.root);
        let w = line.chars().count() as f32 * 12. + 24.;
        let w = w.clamp(82., 256.);
        if s.phase == Phase::Loading {
            draw.board(sheet, Board::Gauge, -113., -55., 226., 110.);
            draw.text(sheet, &line, 0., -40., 12., GOLD, Side::Middle);
            let track = draw.node(sheet, -96., -29., 192., 4.);
            let rail = draw
                .commands
                .spawn((track, BackgroundColor(color([69, 82, 76]))))
                .id();
            draw.commands.entity(sheet.root).add_child(rail);
            let name = map_name(&s, &s.map);
            draw.text(
                sheet,
                name,
                0.,
                -12.,
                draw.letters.fit(name, 11., 208.),
                CREAM,
                Side::Middle,
            );
            map_blurb(&mut draw, sheet, &s, &s.map, Vec2::new(0., 10.), 208., 10.);
            draw.text(
                sheet,
                s.pad_hint("loading_pause", "pad_pause"),
                0.,
                40.,
                8.,
                IVORY,
                Side::Middle,
            );
        } else if s.phase == Phase::Break {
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
            guide::opening(&mut draw, sheet, &s, &snapshot, &line, dots, aspect);
        }
    }

    // An external player gives a ready signal, with no percentage or ETA.
    // Move only the glint. The tip and panel stay still and can be cached.
    let glint = &mut layers[9];
    let wanted = if s.phase == Phase::Loading && board && page.is_none() {
        dots.to_string()
    } else {
        String::new()
    };
    if glint.stale(&mut draw, wanted) {
        let sheet = draw.sheet(100. / dots, 3);
        glint.root = Some(sheet.root);
        draw.board(sheet, Board::Bar, -16., -29., 32., 4.);
    }
    if let Some(root) = glint.root {
        let u = 80. * (time.elapsed_secs() * 4.3).sin();
        draw.commands.entity(root).insert(Node {
            position_type: PositionType::Absolute,
            left: px(size.x * 0.5 + u * size.y / dots),
            top: percent(50),
            width: px(0),
            height: px(0),
            ..default()
        });
    }

    // Keep the seat on the outer wall, including the first moment of play
    // when the previous round was skipped. Do not cover a charge or pickup.
    for seat in 0..2.min(s.input.len()) {
        let layer = &mut layers[7 + seat];
        let shown = page.is_none()
            && snapshot.phase != Phase::Menu
            && (s.phase == Phase::Ready
                || (s.phase == Phase::Play && s.now() < 0.78 * r.tick_rate as f64))
            && s.world.players[seat].alive;
        let wanted = if shown {
            format!(
                "{}{dots}{:?}{}",
                s.roles[seat],
                s.settings.language,
                seat_number(&s, seat)
            )
        } else {
            String::new()
        };
        if layer.stale(&mut draw, wanted) {
            let sheet = draw.sheet(100. / dots, 1);
            layer.root = Some(sheet.root);
            draw.board(sheet, Board::Gauge, -11., -7., 22., 14.);
            draw.text(
                sheet,
                &seat_number(&s, seat),
                0.,
                0.,
                8.,
                ROLES[s.roles[seat] % 2],
                Side::Middle,
            );
        }
        if let Some(root) = layer.root
            && let Ok(at) =
                camera.world_to_viewport(eye, snapshot.ground(snapshot.actors[seat].at, 0.6))
        {
            let column = (snapshot.size[0] + 1) as f32 * 12.;
            let x = if at.x < size.x * 0.5 { -column } else { column };
            draw.commands.entity(root).insert(Node {
                position_type: PositionType::Absolute,
                left: px(size.x * 0.5 + x * size.y / dots),
                top: px(at.y),
                width: px(0),
                height: px(0),
                ..default()
            });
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
            (
                s.error,
                s.binding,
                s.rejected,
                &s.map,
                s.playback,
                s.preview_wide,
                s.using_pad(),
                s.pad_for(0),
                s.pad_for(1),
                s.pad_lost()
            ),
            (
                r.wins,
                r.minutes,
                r.fuse,
                r.shrink,
                r.eggs,
                s.league.revision
            ),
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
            let label = &s.language[problem];
            let w = (draw.letters.width(label) * 8. + 26.).clamp(143., 414.);
            draw.board(sheet, Board::Gauge, -w / 2., 122., w, 19.);
            draw.text(
                sheet,
                label,
                0.,
                131.5,
                draw.letters.fit(label, 8., w - 18.),
                RED,
                Side::Middle,
            );
        }
    }
    if s.debug && board {
        // Kept apart: only for tuning, and drawn anew with every tick.
        annotate(&mut draw, &s, &snapshot, camera, eye, size);
    }
}

fn coins(draw: &mut Draw, sheet: Sheet, x: f32, y: f32, won: u32, of: u32, side: Side) {
    let w = of as f32 * 10. - 2.;
    let x = if side == Side::Middle { x - w / 2. } else { x };
    for i in 0..of {
        draw.sign(sheet, Sign::Coin(i < won), x + 10. * i as f32, y, 8. / 7.);
    }
}
/// One value with its picture.
#[allow(clippy::too_many_arguments)]
fn stat(draw: &mut Draw, sheet: Sheet, i: usize, x: f32, y: f32, right: f32, b: Bag, s: &Session) {
    let names = ["item_bomb", "item_fire", "item_speed", "pod"];
    // Once the last harmless charge is used, show the next live fuse.
    if i == 3 && b.quick == 0 {
        let time = fuse(s);
        draw.icon(sheet, "item_bomb", x, y, 18.);
        draw.text(
            sheet,
            &time,
            right,
            y + 9.,
            draw.letters.fit(&time, 9., right - x - 18.),
            [255, 174, 99],
            Side::Right,
        );
        return;
    }
    draw.icon(sheet, names[i], x, y, 18.);
    let mut e = None;
    match i {
        0 => {
            let ink = if b.free > 0 { CREAM } else { [255, 159, 121] };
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
    if let Some(progress) = b.duel {
        draw.board(sheet, Board::Slate, x - 34., -126., 68., 27.);
        draw.text(
            sheet,
            &s.language["points"],
            x - 30.,
            -112.5,
            draw.letters.fit(&s.language["points"], 8., 24.),
            IVORY,
            Side::Left,
        );
        let points = progress.score.to_string();
        draw.text(
            sheet,
            &points,
            x + 12.,
            -112.5,
            draw.letters.fit(&points, 22., 35.),
            GOLD,
            Side::Middle,
        );
        if let Some(status) = progress.status(s) {
            draw.board(sheet, Board::Note, x - 33., 89., 66., 20.);
            draw.text(
                sheet,
                &status,
                x,
                99.,
                draw.letters.fit(&status, 9., 58.),
                CREAM,
                Side::Middle,
            );
        }
    }
    draw.board(sheet, Board::Gauge, x - 34., -98., 68., 186.);
    face(draw, sheet, b.role, x - 24., -91., 48., b.alive);
    let operator = operator(s, b.seat);
    let operator = draw.letters.shorten(&operator, 12.);
    draw.text(
        sheet,
        &operator,
        x,
        -23.,
        draw.letters.fit(&operator, 7.8, 58.),
        CREAM,
        Side::Middle,
    );
    let ink = ROLES[b.role % 2];
    draw.text(
        sheet,
        &s.characters[b.role],
        x,
        -35.,
        draw.letters.fit(&s.characters[b.role], 9.5, 58.),
        ink,
        Side::Middle,
    );
    if b.duel.is_none() {
        coins(
            draw,
            sheet,
            x,
            -13.,
            b.won,
            s.world.rules.wins,
            Side::Middle,
        );
    } else {
        let name = &s.language["duel"];
        draw.text(
            sheet,
            name,
            x,
            -9.,
            draw.letters.fit(name, 8., 59.),
            IVORY,
            Side::Middle,
        );
    }
    for i in 0..4 {
        let y = 0. + 20. * i as f32;
        stat(draw, sheet, i, x - 28., y, x + 28., b, s);
    }
}
/// Above the field on narrow screens, around x, from the height y.
fn flat(draw: &mut Draw, sheet: Sheet, s: &Session, x: f32, y: f32, b: Bag) {
    let (left, top) = (x - 80., y - 26.);
    draw.board(sheet, Board::Gauge, left, top, 160., 54.);
    face(draw, sheet, b.role, left + 8., top + 4., 36., b.alive);
    let operator = b
        .duel
        .and_then(|p| p.status(s))
        .unwrap_or_else(|| draw.letters.shorten(&operator(s, b.seat), 9.));
    draw.text(
        sheet,
        &operator,
        left + 26.,
        top + 45.,
        draw.letters.fit(&operator, 7., 44.),
        CREAM,
        Side::Middle,
    );
    let name = &s.characters[b.role];
    draw.text(
        sheet,
        name,
        left + 54.,
        top + 12.,
        draw.letters.fit(name, 8., 50.),
        ROLES[b.role % 2],
        Side::Left,
    );
    if let Some(progress) = b.duel {
        let points = progress.score.to_string();
        draw.text(
            sheet,
            &points,
            left + 128.,
            top + 10.7,
            draw.letters.fit(&points, 17., 46.),
            GOLD,
            Side::Middle,
        );
    } else {
        coins(
            draw,
            sheet,
            left + 106.,
            top + 8.,
            b.won,
            s.world.rules.wins,
            Side::Left,
        );
    }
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
        Row::Control(i) => plain(controller(s, i)),
        Row::Role(i) => {
            let role = s.roles[i];
            Some(Value::Text(s.characters[role].clone(), ROLES[role % 2]))
        }
        Row::Wins => plain(r.wins.to_string()),
        Row::Minutes if r.minutes == 0 => plain(&t["unlimited"]),
        Row::Minutes => plain(format!("{} {}", r.minutes, t["minutes"])),
        Row::Fuse => plain(fuse(s)),
        Row::Shrink if r.shrink && r.minutes == 0 => plain(&t["shrink_untimed"]),
        Row::Shrink => switch(r.shrink),
        Row::Eggs => switch(r.eggs),
        Row::Mode => Some(Value::Text(
            t[if r.duel { "duel" } else { "classic" }].clone(),
            GOLD,
        )),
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
        Row::Editor => "editor",
        Row::League => "cup",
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
        Row::Mode => "mode",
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
        Row::Leave if s.league.active() => "cup_out",
        Row::Leave => "leave",
        Row::Again if s.playback => "watchagain",
        Row::Again => "again",
        Row::Change => "change",
        Row::Home => "home",
    };
    &s.language[key]
}

fn map_name<'a>(s: &'a Session, id: &'a str) -> &'a str {
    if !s.testing_map()
        && let Some(name) = id.strip_prefix("custom_")
    {
        return name;
    }
    s.language
        .get(&format!("map_{id}"))
        .map(String::as_str)
        .unwrap_or(id)
}
fn map_picture(draw: &mut Draw, sheet: Sheet, s: &Session, id: &str, x: f32, y: f32, w: f32) {
    if id == "random" {
        // A little stack of the available photographs.
        for (i, name) in s
            .map_cards()
            .rev()
            .filter(|name| *name != "mosaic" && !name.starts_with("custom_"))
            .take(3)
            .enumerate()
        {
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
    let id = if id.starts_with("custom_") {
        "custom"
    } else {
        id
    };
    let Some(lines) = s.language.get(&format!("blurb_{id}")) else {
        return;
    };
    let n = lines.split('|').count() as f32;
    for (i, line) in lines.split('|').enumerate() {
        let size = draw.letters.fit(line, base, width);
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
    let n = s.map_cards().count() + 1;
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
        let (base, wide) = s.sizes(index).unwrap_or(("random", None));
        let id = if s.preview_wide {
            wide.unwrap_or(base)
        } else {
            base
        };
        let x = offset as f32 * 165.;
        let active = offset == 0;
        let w = if active { 168. } else { 138. };
        let h = if active { 190. } else { 152. };
        draw.board(sheet, Board::Gauge, x - w / 2., -h / 2., w, h);
        let top = 10. - h / 2.;
        let preview = w - 18.;
        map_picture(draw, sheet, s, id, x, top + preview * 0.357, preview);
        if id == s.chosen_map() {
            let selected = &s.language["selected"];
            let width = draw.letters.width(selected) * 7. + 12.;
            draw.board(sheet, Board::Note, x - width * 0.5, top - 3., width, 13.);
            draw.text(sheet, selected, x, top + 3.5, 7., GOLD, Side::Middle);
        }
        let y = top + preview * 0.714 + 14.;
        if active {
            draw.board(sheet, Board::Bar, x - w / 2. + 9., y - 10., w - 18., 20.);
            draw.sign(sheet, Sign::Arrow(false), x - w / 2. + 16., y - 3.5, 1.);
            draw.sign(sheet, Sign::Arrow(true), x + w / 2. - 22., y - 3.5, 1.);
        }
        let group = s.language.get(&format!("group_{base}"));
        let title = if active && wide.is_some() {
            group.map_or_else(|| map_name(s, id), String::as_str)
        } else {
            map_name(s, id)
        };
        let size = draw.letters.fit(
            title,
            if active { 11. } else { 8.5 },
            if active { 124. } else { w - 16. },
        );
        draw.text(
            sheet,
            title,
            x,
            y,
            size,
            if active { DARK } else { GOLD },
            Side::Middle,
        );
        if active && let Some(other) = wide {
            for (item, side) in [(base, -1.), (other, 1.)] {
                let u = x + side * 37.5;
                let v = y + 19.4;
                let selected = item == id;
                let label = s
                    .language
                    .get(&format!("size_{item}"))
                    .map_or(item, String::as_str);
                let size = draw.letters.fit(label, 7.2, 66.);
                draw.board(
                    sheet,
                    if selected { Board::Bar } else { Board::Note },
                    u - 36.6,
                    v - 7.3,
                    73.2,
                    14.6,
                );
                draw.text(
                    sheet,
                    label,
                    u,
                    v,
                    size,
                    if selected { DARK } else { IVORY },
                    Side::Middle,
                );
            }
        }
        map_blurb(
            draw,
            sheet,
            s,
            id,
            Vec2::new(
                x,
                y + if !active {
                    21.
                } else if wide.is_some() {
                    40.
                } else {
                    30.
                },
            ),
            w - 18.,
            if active { 8. } else { 6.8 },
        );
    }
    draw.board(sheet, Board::Note, -24., 100., 48., 16.);
    let hint = if matches!(s.sizes(at), Some((_, Some(_)))) {
        s.pad_hint("browse_sizes", "pad_sizes")
    } else {
        s.pad_hint("browse_maps", "pad_browse")
    };
    let width = (draw.letters.width(hint) * 7. + 20.).min(376.);
    draw.board(sheet, Board::Note, -width / 2., 119., width, 18.);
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
        hint,
        0.,
        128.,
        draw.letters.fit(hint, 7., width - 16.),
        IVORY,
        Side::Middle,
    );
}
fn draw_page(draw: &mut Draw, sheet: Sheet, s: &Session, page: Page) {
    if page == Page::Editor {
        return;
    }
    if page == Page::League {
        return arena::menu(draw, sheet, s);
    }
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
    } else if s.using_pad() && page == Page::Setup {
        if s.input.iter().all(|&i| i == 0) {
            "pad_turn"
        } else {
            "pad_join"
        }
    } else if s.using_pad() && matches!(page, Page::Title | Page::Pause | Page::Result) {
        "pad_title"
    } else if s.using_pad() {
        "pad_hint"
    } else if matches!(page, Page::Title | Page::Pause | Page::Result) {
        "hinttitle"
    } else {
        "hint"
    };
    if s.error.is_none() && !matches!(page, Page::Help | Page::Maps | Page::Bindings) {
        let w = (draw.letters.width(&t[hint]) * 7.2 + 18.).min(378.);
        draw.board(sheet, Board::Note, -w * 0.5, 125., w, 16.);
        let ink = if warning { GOLD } else { IVORY };
        draw.text(
            sheet,
            &t[hint],
            0.,
            133.,
            draw.letters.fit(&t[hint], 7.2, w - 15.),
            ink,
            Side::Middle,
        );
    }
    match page {
        Page::Title => {
            let y = 122. - (rows.len() as f32 * 20. + 12.);
            draw.board(sheet, Board::Slate, -68., y, 136., 122. - y);
            for (i, &row) in rows.iter().enumerate() {
                place(draw, row, 0., y + 16. + 20. * i as f32, 120.);
            }
        }
        Page::League | Page::Editor => unreachable!(),
        Page::Setup => {
            draw.board(sheet, Board::Wood, -56., -132., 112., 26.);
            draw.text(sheet, &t["setup"], 0., -118.5, 13., CREAM, Side::Middle);
            let sides: Vec<_> = t["side"].split('|').collect();
            for seat in 0..s.input.len() {
                let x = if seat % 2 == 0 { -168. } else { 168. };
                let keyboard = s.input[seat] == 0;
                let single = keyboard && s.input.iter().filter(|&&v| v == 0).count() == 1;
                let pad = s.pad_for(seat).is_some();
                let height = if single || pad {
                    104.
                } else if keyboard {
                    88.
                } else {
                    74.
                };
                draw.board(sheet, Board::Slate, x - 74., -62., 148., height);
                let ink = ROLES[s.roles[seat] % 2];
                let name = sides.get(seat).copied().unwrap_or_default();
                let heading = format!("{}  {name}", seat_number(s, seat));
                draw.text(sheet, &heading, x, -48., 9., ink, Side::Middle);
                if keyboard {
                    let keys = key_strip(s, seat);
                    draw.text(
                        sheet,
                        &keys,
                        x,
                        11.,
                        draw.letters.fit(&keys, 8.2, 132.),
                        CREAM,
                        Side::Middle,
                    );
                    if single || pad {
                        let line = if pad && !single {
                            "pad_switch"
                        } else if pad {
                            "pad_pause"
                        } else {
                            "keysone"
                        };
                        draw.text(
                            sheet,
                            &t[line],
                            x,
                            27.,
                            draw.letters.fit(&t[line], 7.2, 132.),
                            GOLD,
                            Side::Middle,
                        );
                    }
                }
                place(draw, Row::Control(seat), x, -27., 134.);
                place(draw, Row::Role(seat), x, -8., 134.);
            }
            draw.board(sheet, Board::Slate, -90., -96., 180., 218.);
            let duel = s.world.rules.duel;
            let jump = 15.2;
            let options = rows.iter().copied().skip(s.input.len() * 2);
            for (i, row) in options.take_while(|&row| row != Row::Begin).enumerate() {
                place(draw, row, 0., -83. + jump * i as f32, 164.);
            }
            let id = s.chosen_map();
            if duel {
                map_picture(draw, sheet, s, id, -47., 6., 55.);
                map_blurb(draw, sheet, s, id, Vec2::new(31., 6.), 91., 6.8);
                let details = &t["rules_duel"];
                for (i, line) in details.split('|').enumerate() {
                    let ink = if i == 0 { GOLD } else { IVORY };
                    draw.text(
                        sheet,
                        line,
                        0.,
                        34. + i as f32 * 11.,
                        draw.letters.fit(line, 8., 158.),
                        ink,
                        Side::Middle,
                    );
                }
            } else {
                map_picture(draw, sheet, s, id, -47., 41., 62.);
                map_blurb(draw, sheet, s, id, Vec2::new(35., 33.), 86., 6.6);
                let key = match chosen {
                    Some(Row::Map) if s.using_pad() => Some("pad_map"),
                    Some(Row::Map) => Some("see_maps"),
                    Some(Row::Mode) => Some("choose_mode"),
                    Some(Row::Begin) => Some("ready_map"),
                    _ => None,
                };
                if let Some(key) = key {
                    draw.text(
                        sheet,
                        &t[key],
                        35.,
                        54.,
                        draw.letters.fit(&t[key], 7., 86.),
                        GOLD,
                        Side::Middle,
                    );
                }
            }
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
            draw.board(sheet, Board::Gauge, -94., -97., 188., 194.);
            draw.board(sheet, Board::Wood, -40., -112., 80., 26.);
            draw.text(sheet, &t["paused"], 0., -98.5, 13., CREAM, Side::Middle);
            let map = map_name(s, &s.map);
            draw.text(
                sheet,
                map,
                0.,
                -73.,
                draw.letters.fit(map, 11., 174.),
                CREAM,
                Side::Middle,
            );
            let clock = match s.world.rules.minutes {
                0 => t["unlimited"].clone(),
                n => format!("{n} {}", t["minutes"]),
            };
            let details = format!("{clock}   ·   {} {}", t["fuse"], fuse(s));
            draw.text(
                sheet,
                &details,
                0.,
                -41.,
                draw.letters.fit(&details, 8., 173.),
                IVORY,
                Side::Middle,
            );
            let lost = s
                .pad_lost()
                .map(|seat| t["pad_lost"].replace("{}", &seat_number(s, seat)));
            let prompt = lost.as_deref().unwrap_or_else(|| {
                if s.using_pad() || (0..2).any(|i| s.pad_for(i).is_some()) {
                    &t["pad_resume"]
                } else {
                    &t["returning"]
                }
            });
            draw.text(
                sheet,
                prompt,
                0.,
                82.,
                draw.letters.fit(prompt, 7.4, 174.),
                if lost.is_some() { GOLD } else { IVORY },
                Side::Middle,
            );
            let round = if s.world.rules.duel {
                t["duel"].clone()
            } else {
                t["round"].replace("{}", &(s.round() + 1).to_string())
            };
            let [a, b] = s.display_score();
            draw.text(
                sheet,
                &format!("{round}   {a} : {b}"),
                0.,
                -53.,
                8.8,
                GOLD,
                Side::Middle,
            );
            for (i, &row) in rows.iter().enumerate() {
                place(draw, row, 0., -16. + 22. * i as f32, 148.);
            }
        }
        Page::Result => result(draw, sheet, s, &rows, chosen),
    }
}
fn result(draw: &mut Draw, sheet: Sheet, s: &Session, rows: &[Row], chosen: Option<Row>) {
    let t = &s.language;
    const X: f32 = 116.;
    draw.board(sheet, Board::Gauge, X - 112., -62., 224., 182.);
    let rule = draw.node(sheet, X - 100., -14., 200., 0.8);
    let line = draw
        .commands
        .spawn((rule, BackgroundColor(color([79, 91, 84]))))
        .id();
    draw.commands.entity(sheet.root).add_child(line);
    for seat in 0..s.input.len().min(2) {
        let (x, role) = (if seat == 0 { X - 100. } else { X + 62. }, s.roles[seat]);
        face(
            draw,
            sheet,
            role,
            x + 3.,
            -56.,
            31.,
            s.winner != Some(1 - seat),
        );
        let who = draw.letters.shorten(&operator(s, seat), 14.);
        let mark = if seat == 0 { X - 62. } else { X + 62. };
        draw.text(
            sheet,
            &who,
            mark,
            -20.,
            draw.letters.fit(&who, 7.6, 84.),
            ROLES[role % 2],
            Side::Middle,
        );
        let side = if seat == 0 { Side::Left } else { Side::Right };
        let at = if seat == 0 { X - 54. } else { X + 54. };
        let ink = if s.winner == Some(seat) { GOLD } else { CREAM };
        let digits = s.display_score()[seat].to_string();
        let scale = if digits.len() > 2 { 2.55 } else { 3.15 };
        draw.number(sheet, &digits, at, -41. - 4.5 * scale, scale, ink, side);
    }
    draw.number(sheet, ":", X, -52., 2.6, DIM, Side::Middle);
    if let Some(d) = &s.world.duel {
        let labels = [
            (
                "knockouts",
                [
                    d.score[0].saturating_sub(d.self_kills[1]),
                    d.score[1].saturating_sub(d.self_kills[0]),
                ],
            ),
            ("own_blast", d.self_kills),
            ("best_run", d.best),
        ];
        let result = if d.overtime { "overtime" } else { "duel" };
        draw.text(sheet, &t[result], X, -5., 8.8, GOLD, Side::Middle);
        for (i, (key, values)) in labels.into_iter().enumerate() {
            let y = 10. + i as f32 * 16.;
            draw.text(
                sheet,
                &t[key],
                X,
                y,
                draw.letters.fit(&t[key], 9., 126.),
                IVORY,
                Side::Middle,
            );
            for (seat, n) in values.into_iter().enumerate() {
                let x = X + if seat == 0 { -84. } else { 84. };
                draw.number(
                    sheet,
                    &n.to_string(),
                    x,
                    y - 5.5,
                    1.25,
                    ROLES[s.roles[seat] % 2],
                    Side::Middle,
                );
            }
        }
    } else {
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
            let y = -6. + 11. * i as f32;
            draw.text(sheet, &t[name], X, y, 7.5, IVORY, Side::Middle);
            for (seat, side) in [(0, Side::Left), (1, Side::Right)] {
                let x = if seat == 0 { X - 90. } else { X + 90. };
                let n = s.tally.get(seat).map_or(0, get);
                let other = s.tally.get(1 - seat).map_or(0, get);
                let ink = if n > other {
                    ROLES[s.roles[seat] % 2]
                } else {
                    CREAM
                };
                draw.number(sheet, &n.to_string(), x, y - 4.5, 1., ink, side);
            }
        }
    }
    for (i, &row) in rows.iter().enumerate() {
        let y = 66. + 19. * i as f32;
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
    let hint = if s.using_pad() && s.binding.is_some() {
        "pad_capture"
    } else if s.using_pad() {
        "pad_binding"
    } else if s.rejected {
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
    let guide = s.pages.last() == Some(&(Page::Help, 1));
    let title = if guide { "guide_title" } else { "help" };
    let link = if guide {
        "guide_controls"
    } else {
        "guide_title"
    };
    draw.board(sheet, Board::Gauge, -196., -126., 392., 260.);
    draw.board(sheet, Board::Wood, -58., -138., 116., 26.);
    draw.text(
        sheet,
        &t[title],
        0.,
        -124.5,
        draw.letters.fit(&t[title], 13., 104.),
        CREAM,
        Side::Middle,
    );
    let count = if guide { "2 / 2" } else { "1 / 2" };
    draw.text(sheet, count, -160., -116., 8., IVORY, Side::Middle);
    draw.board(sheet, Board::Cap, 81., -125., 105., 18.);
    draw.sign(sheet, Sign::Arrow(false), 86., -120., 1.);
    draw.sign(sheet, Sign::Arrow(true), 175., -120., 1.);
    draw.text(
        sheet,
        &t[link],
        133.5,
        -117.,
        draw.letters.fit(&t[link], 8.5, 77.),
        DARK,
        Side::Middle,
    );
    if guide {
        return guide::page(draw, sheet, s);
    }
    if s.using_pad() {
        for (i, (x, action, button)) in [(-94., "move", "pad_stick"), (94., "bomb", "pad_shot")]
            .into_iter()
            .enumerate()
        {
            draw.text(sheet, &t[action], x, -96., 10., ROLES[i], Side::Middle);
            draw.board(sheet, Board::Cap, x - 68., -82., 136., 32.);
            draw.text(
                sheet,
                &t[button],
                x,
                -68.,
                draw.letters.fit(&t[button], 11., 123.),
                DARK,
                Side::Middle,
            );
        }
    } else {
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
    }
    let one = s.pad_hint("keysone", "pad_help");
    draw.text(
        sheet,
        one,
        0.,
        -27.,
        draw.letters.fit(one, 7.6, 367.),
        IVORY,
        Side::Middle,
    );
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
        s.pad_hint("other", "pad_other"),
        0.,
        105.,
        draw.letters
            .fit(s.pad_hint("other", "pad_other"), 7.5, 370.),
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
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seat_labels_follow_bindings_even_after_swapping_roles() {
        let mut s = Session::with(
            bomber_core::Rules::default(),
            Default::default(),
            vec![],
            701,
        );
        s.input = vec![0, 0];
        s.roles.swap(0, 1);
        s.settings.keys[4] = "E".to_string();
        assert!(key_strip(&s, 0).ends_with(" E"));
        assert!(key_strip(&s, 1).ends_with(s.key_name(9)));
        assert_ne!(operator(&s, 0), operator(&s, 1));
        assert!(operator(&s, 0).ends_with(&s.language["keyboard"]));
        s.playback = true;
        assert_eq!(controller(&s, 0), s.language["replay"]);
    }
    #[test]
    fn fuse_and_countdown_use_the_live_rules_on_a_random_board() {
        let mut s = Session::with(
            bomber_core::Rules::default(),
            Default::default(),
            vec![],
            702,
        );
        s.random_map = true;
        s.map = "jungle".into();
        assert_eq!(s.chosen_map(), "random");
        assert_eq!(map_name(&s, &s.map), s.language["map_jungle"]);
        for (ticks, value) in [(120, "2"), (150, "2.5"), (180, "3")] {
            s.world.rules.fuse = ticks;
            assert_eq!(fuse(&s), format!("{value} {}", s.language["seconds"]));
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
