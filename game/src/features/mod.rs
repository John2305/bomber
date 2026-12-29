//! Per-map overlays run between arena construction and the particle pass.
use bevy::prelude::*;

mod curtains;
mod grooves;
mod kites;
mod letterpress;
mod post_office;
mod rooftops;
mod screens;
mod water;

pub fn install(app: &mut App) {
    app.add_systems(Update, curtains::draw.in_set(crate::MapFeatures));
    app.add_systems(Update, post_office::draw.in_set(crate::MapFeatures));
    app.add_systems(Update, grooves::draw.in_set(crate::MapFeatures));
    app.add_systems(Update, kites::draw.in_set(crate::MapFeatures));
    app.add_systems(Update, letterpress::draw.in_set(crate::MapFeatures));
    app.add_systems(Update, rooftops::draw.in_set(crate::MapFeatures));
    app.add_systems(Update, screens::draw.in_set(crate::MapFeatures));
    app.add_systems(Update, water::draw.in_set(crate::MapFeatures));
}
