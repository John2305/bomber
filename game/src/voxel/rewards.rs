//! Contrast at board scale. Reuse the forms and the lettering in the models,
//! including when they break apart. Only the finish changes. No item data
//! comes into the painter.
use super::Palette;

type Ink = [u8; 3];
const IVORY: Ink = [255, 243, 192];
const GOLD: Ink = [255, 193, 56];
const BRONZE: Ink = [99, 55, 33];

/// The five workshop skins share a flower-shaped clasp. Match the enamel
/// behind its petals to the local paper, roof tiles or shuttle thread.
pub(crate) fn enamel(theme: &str) -> Ink {
    match theme {
        "pinwheel" => [130, 44, 68],
        "cloudstep" => [21, 89, 86],
        "shuttle" => [39, 54, 104],
        "windsock" => [98, 55, 37],
        _ => [78, 51, 88],
    }
}

impl Palette {
    fn paint(&mut self, keys: &[u8], ink: Ink) {
        for &key in keys {
            self.ink[key as usize] = ink;
        }
    }

    fn shade(&mut self, strength: f32) {
        for ink in &mut self.ink {
            *ink = ink.map(|c| (f32::from(c) * strength).round() as u8);
        }
    }

    /// Applied once when baking a mesh, before the usual lighting and
    /// ambient occlusion. Use broad light and dark areas even on small props.
    pub(crate) fn on_board(&self, model: &str, enamel: Ink) -> Option<Self> {
        let mut p = self.clone();
        let name = model.strip_prefix("break_").unwrap_or(model);
        match name {
            "letterpress_gilt" => {
                p.paint(b"z", [61, 38, 23]);
                p.paint(b"Xw", IVORY);
                p.paint(b"y", GOLD);
            }
            "post_office_registered" => {
                // A broad gold ribbon on oxblood paper, with a pale seal.
                p.paint(b"r", [89, 20, 39]);
                p.paint(b"y", [255, 206, 77]);
                p.paint(b"z", IVORY);
            }
            "bathhouse_duck" => {
                p.paint(b"y", [255, 218, 81]);
                p.paint(b"G", [16, 70, 91]);
                p.paint(b"I", [69, 195, 206]);
                p.paint(b"cd", [220, 86, 27]);
            }
            "cue_hall_gold" => {
                p.paint(b"z", [39, 50, 36]);
                p.paint(b"v", [70, 40, 24]);
                p.paint(b"y", GOLD);
            }
            "mosaic_flower" => {
                p.paint(b"zr", enamel);
                p.paint(b"v", IVORY);
                p.paint(b"y", [238, 162, 40]);
            }
            "rooftops_lamp" | "shadow_theatre_lantern" | "kite_hill_spool" | "dockyard_buoy" => {
                p.paint(b"X", IVORY);
                p.paint(b"y", GOLD);
                p.paint(b"z", BRONZE);
                match name {
                    "rooftops_lamp" => p.paint(b"r", [71, 23, 58]),
                    "shadow_theatre_lantern" => p.paint(b"Ga", [147, 43, 24]),
                    "kite_hill_spool" => p.paint(b"Gr", [107, 32, 48]),
                    _ => p.paint(b"g", [20, 63, 68]),
                }
            }
            // Keep the contents of the shop, bath and letter cases visible,
            // but reserve the bright seals and lamp wicks for the prizes.
            "pot_a" | "pot_b" => p.shade(0.79),
            n if n.starts_with("letterpress_bundle") => p.shade(0.78),
            "post_office_parcel0"
            | "post_office_parcel1"
            | "post_office_sack"
            | "post_office_bundle" => p.shade(0.74),
            n if n.starts_with("bathhouse_pail") || n.starts_with("cue_hall_case") => p.shade(0.78),
            n if n.starts_with("kite_hill_fold")
                || n.starts_with("dockyard_catch")
                || n.starts_with("mosaic_chest")
                || n.starts_with("atelier_") && n.contains("_chest") =>
            {
                p.shade(0.87)
            }
            _ => return None,
        }
        Some(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::voxel::{Library, assets};

    #[test]
    fn painted_jungle_shells_reassemble_voxel_for_voxel() {
        use crate::voxel::Model;
        use bevy::prelude::IVec3;
        use std::collections::HashMap;

        fn cubes(model: &Model) -> HashMap<IVec3, u8> {
            let mut out = HashMap::new();
            for (i, part) in model.parts.iter().enumerate() {
                let origin = (model.rest(i) - part.pivot).as_ivec3();
                let [w, h, d] = part.size;
                for y in 0..h {
                    for z in 0..d {
                        for x in 0..w {
                            let color = part.cell([x, y, z]);
                            if color != 0 {
                                let at = origin + IVec3::new(x, y, z);
                                assert!(out.insert(at, color).is_none(), "overlap at {at}");
                            }
                        }
                    }
                }
            }
            out
        }

        let lib = Library::load(&assets()).unwrap();
        for name in crate::theme::Theme::load("jungle").unwrap().field.eggs {
            let broken = format!("break_{name}");
            let shell = cubes(lib.model(&name));
            assert!(!shell.values().any(|&c| c == b'f' || c == b'V'));
            assert!(lib.palette.on_board(&name, enamel("jungle")).is_none());
            assert!(lib.palette.on_board(&broken, enamel("jungle")).is_none());
            assert!(shell == cubes(lib.model(&broken)), "{name}");
        }
    }

    #[test]
    fn shells_and_fragments_keep_the_same_finish_across_skin_changes() {
        let p = Library::load(&assets()).unwrap().palette;
        let a = enamel("cloudstep");
        let b = enamel("pinwheel");
        let flower = p.on_board("mosaic_flower", a).unwrap();
        let part = p.on_board("break_mosaic_flower", a).unwrap();
        assert_eq!(flower.ink, part.ink);
        assert_ne!(flower.ink, p.on_board("mosaic_flower", b).unwrap().ink);
        assert_eq!(flower.ink(b'v'), IVORY);
        assert!(p.on_board("bomb_1", a).is_none());
        assert!(p.on_board("item_fire", a).is_none());
    }
}
