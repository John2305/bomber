//! The display of the game. See `docs/display.md`.
use bevy::prelude::*;
pub mod actors;
mod arena;
mod bombs;
pub mod clip;
mod effects;
mod eggs;
mod underfoot;
#[rustfmt::skip]
mod features;
mod bindings;
mod flames;
mod input;
mod interface;
mod items;
pub mod language;
pub mod menu;
pub mod scene;
pub mod session;
pub mod settings;
pub mod shade;
mod skin;
pub mod sound;
mod stage;
pub mod theme;
pub mod view;
pub mod voxel;
mod words;

/// Map-specific systems run after the board, before loose particles, UI
/// and the final light pass. They share the same Snapshot and Happening.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub struct MapFeatures;

/// Shows the session. Shared with the offscreen fixture, which feeds
/// [`session::update`] with its own clock and keys.
pub struct DisplayPlugin;
impl Plugin for DisplayPlugin {
    fn build(&self, app: &mut App) {
        sound::register(app);
        features::install(app);
        features::editor::mount(app, |s| {
            (s.page() == Some(menu::Page::Editor)).then_some((&s.editor, s.using_pad()))
        });

        let kit = scene::Kit::load().unwrap_or_else(|e| {
            bomber_protocol::report(&format!("Models: {e}"));
            panic!("{e}")
        });
        // A removed model must remove its optional board from the menu.
        let mut s = app.world_mut().resource_mut::<session::Session>();
        s.maps.retain(|name| {
            let id = name.strip_suffix("_wide").unwrap_or(name);
            let id = if bomber_core::mosaic::custom_id(id) {
                "mosaic"
            } else {
                id
            };
            theme::Theme::load(id).is_ok_and(|t| t.missing(&kit).is_empty())
        });
        if !s.playback
            && s.phase == session::Phase::Menu
            && !s.maps.is_empty()
            && !s.maps.contains(&s.map)
        {
            let fallback = s.maps[0].clone();
            if let Err(e) = s.select_map(&fallback, false) {
                bomber_protocol::report(&e)
            }
        }
        let moves = actors::Moves::load(&kit).unwrap_or_else(|e| {
            bomber_protocol::report(&format!("Movements: {e}"));
            panic!("{e}")
        });
        let first = app.world().resource::<session::Session>().snapshot();
        let map = app
            .world()
            .resource::<session::Session>()
            .theme_id()
            .to_owned();
        let theme = theme::Theme::load(&map).unwrap_or_else(|e| {
            bomber_protocol::report(&format!("Map: {e}"));
            panic!("{e}")
        });
        let letters = words::Letters::load(&mut app.world_mut().resource_mut());
        app.add_plugins(shade::ShadePlugin)
            .insert_resource(letters)
            .insert_resource(ClearColor(Color::BLACK))
            .insert_resource(first)
            .insert_resource(kit)
            .insert_resource(moves)
            .insert_resource(theme)
            .add_message::<view::Happening>()
            .add_message::<session::Cue>()
            .init_resource::<scene::Target>()
            .init_resource::<scene::Lens>()
            .init_resource::<effects::Cloud>()
            .init_resource::<skin::Skin>()
            .configure_sets(Update, view::Present.after(view::capture))
            .configure_sets(
                Update,
                MapFeatures
                    .in_set(view::Present)
                    .after(arena::draw)
                    .before(effects::draw),
            )
            .add_systems(Startup, scene::setup)
            .add_systems(
                Update,
                (
                    session::update,
                    view::capture,
                    shade::clear,
                    scene::quality,
                    theme::follow,
                    sound::play,
                )
                    .chain(),
            )
            .add_systems(
                Update,
                (
                    arena::build,
                    arena::draw,
                    (underfoot::leaves, underfoot::visitors, eggs::draw).chain(),
                    items::draw,
                    flames::draw,
                    bombs::draw,
                    actors::draw,
                    actors::dazed,
                    stage::draw,
                    effects::draw,
                    words::draw,
                    interface::erase,
                    interface::draw,
                    interface::gifts::draw,
                    interface::pop,
                )
                    .chain()
                    .after(theme::follow)
                    .in_set(view::Present),
            )
            .add_systems(
                Update,
                (scene::film, shade::paint).chain().after(view::Present),
            );
    }
}
pub use scene::Target;
