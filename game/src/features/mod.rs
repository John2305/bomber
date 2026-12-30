//! Per-map overlays run between arena construction and the particle pass.
use bevy::prelude::*;

mod duel;
pub mod editor;
mod grooves;
mod kites;
mod letterpress;
mod rooftops;
mod scenery;
mod shared;
pub(crate) mod switches;
mod water;

/// The display supplies the material for a themed bend or its straight link.
#[derive(Resource)]
pub(crate) struct RailArt(pub fn(&mut crate::scene::Props, &str, bool, Transform) -> Entity);

pub fn install(app: &mut App) {
    app.add_systems(Startup, shared::install);
    app.add_systems(Update, scenery::draw.in_set(crate::MapFeatures));
    app.add_systems(Update, grooves::draw.in_set(crate::MapFeatures));
    app.add_systems(Update, kites::draw.in_set(crate::MapFeatures));
    app.add_systems(Update, letterpress::draw.in_set(crate::MapFeatures));
    app.add_systems(Update, duel::draw.in_set(crate::MapFeatures));
    app.add_systems(Update, rooftops::draw.in_set(crate::MapFeatures));
    app.add_systems(Update, switches::draw.in_set(crate::MapFeatures));
    app.add_systems(Update, water::draw.in_set(crate::MapFeatures));
}
