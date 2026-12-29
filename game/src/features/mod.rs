//! Per-map overlays run between arena construction and the particle pass.
use bevy::prelude::*;

mod curtains;
mod grooves;
mod post_office;

pub fn install(app: &mut App) {
    app.add_systems(Update, curtains::draw.in_set(crate::MapFeatures));
    app.add_systems(Update, post_office::draw.in_set(crate::MapFeatures));
    app.add_systems(Update, grooves::draw.in_set(crate::MapFeatures));
}
