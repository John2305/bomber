//! Per-map overlays run between arena construction and the particle pass.
use bevy::prelude::*;

mod post_office;

pub fn install(app: &mut App) {
    app.add_systems(Update, post_office::draw.in_set(crate::MapFeatures));
}
