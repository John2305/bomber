//! A mixed board must still have readable mechanisms after an optional
//! scenery pack is removed from the installed game.
use crate::{
    scene::Kit,
    voxel::{Library, Model},
};
use bevy::prelude::ResMut;
use std::sync::Arc;

macro_rules! models {
    ($($id:literal),+ $(,)?) => {
        &[$(($id, include_str!(concat!("../../../assets/voxel/", $id, ".txt")))),+]
    };
}

const SHARED: &[(&str, &str)] = models![
    "post_office_mark",
    "post_office_sort",
    "cue_hall_bank",
    "cue_hall_glint",
    "cue_hall_trace",
    "bathhouse_drops",
    "bathhouse_jet",
    "bathhouse_rill",
    "bathhouse_spray",
    "letterpress_rule",
    "letterpress_crossing",
    "shadow_theatre_arc0",
    "shadow_theatre_arc1",
    "shadow_theatre_glint",
    "shadow_theatre_pin",
    "shadow_theatre_rail",
    "shadow_theatre_shutter",
    "dockyard_curb",
    "dockyard_sea",
    "dockyard_surf",
    "dockyard_tug0",
    "dockyard_tug1",
    "dockyard_wake",
    "kite_hill_cord",
    "kite_hill_knot",
    "kite_hill_port",
    "kite_hill_starboard",
    "kite_hill_swallow",
    "switch_cheese",
    "break_switch_cheese",
    "switch_shutter",
    "break_switch_shutter",
    "switch_spike",
    "switch_rose",
    "switch_vane",
    "switch_alert",
    "switch_wisp",
    "objective_gem1",
    "objective_gem2",
    "objective_gem3",
    "objective_bug",
    "objective_step",
    "objective_ring",
];

fn supply(library: &mut Library) {
    for &(name, source) in SHARED {
        if !library.models.contains_key(name)
            && let Ok(model) = Model::parse(source, &library.palette)
        {
            library.models.insert(name.to_owned(), Arc::new(model));
        }
    }
}

pub(super) fn install(mut kit: ResMut<Kit>) {
    supply(&mut kit.library);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::voxel::Palette;
    #[test]
    fn independent_of_optional_model_files_at_runtime() {
        let palette = Palette::parse(include_str!("../../../assets/voxel/palette.txt")).unwrap();
        let mut library = Library {
            palette,
            models: Default::default(),
        };
        supply(&mut library);
        assert_eq!(library.models.len(), SHARED.len());
        let original = library.models["cue_hall_bank"].clone();
        supply(&mut library);
        assert!(Arc::ptr_eq(&original, &library.models["cue_hall_bank"]));
        for &(name, _) in SHARED {
            assert_eq!(library.models[name].name, name);
            assert!(!library.models[name].parts.is_empty());
        }
    }
}
