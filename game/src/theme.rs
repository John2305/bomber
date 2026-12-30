//! Maps. Everything that makes a place look and sound the way it does stands
//! in one file of `assets/themes`. The other modules only know the lists of
//! this module, never the name of a model that belongs to one map.
use crate::{
    scene::{Kit, Look},
    session::Session,
    shade::{Cubes, Glow},
    voxel::assets,
};
use bevy::prelude::*;
use serde::Deserialize;

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Ground {
    pub even: Vec<String>,
    pub odd: Vec<String>,
}
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Field {
    pub pillars: Vec<String>,
    pub boxes: Vec<String>,
    /// Boxes that are only turned by halves.
    pub straight: Vec<String>,
    pub eggs: Vec<String>,
    /// Warning, growing, grown.
    pub thorns: [String; 3],
    pub thornlight: Vec3,
}
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Edge {
    pub walls: Vec<String>,
    pub corners: Vec<String>,
}
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Outside {
    pub ground: Vec<String>,
    pub near: Vec<String>,
    pub far: Vec<String>,
    pub tall: Vec<String>,
    pub low: String,
}
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Light {
    /// Toward the sun.
    pub sun: Vec3,
    pub warm: Vec3,
    pub sky: Vec3,
    pub below: Vec3,
    pub back: [u8; 3],
    pub clouds: f32,
    pub wind: f32,
}
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Air {
    pub drift: Vec<String>,
    pub cheer: Vec<String>,
}
/// Names of files in `assets/sound`.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Music {
    pub menu: String,
    pub battle: String,
    pub tense: String,
}
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Prop {
    pub model: String,
    pub x: f32,
    pub z: f32,
    #[serde(default)]
    pub turn: i32,
    #[serde(default)]
    pub clip: String,
}
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Stage {
    pub menu: Vec<Prop>,
    pub podium: Vec<Prop>,
}
/// Surface treatment, independent of the rules and animation rig.
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    #[default]
    Smooth,
    Pixel,
    /// The board feature draws its own text and symbols.
    Letters,
}
impl Style {
    pub fn custom_pieces(self) -> bool {
        self == Self::Letters
    }
    pub fn for_model(self, name: &str) -> Self {
        if crate::actors::CAST.contains(&name) {
            Self::Pixel
        } else {
            self
        }
    }
}

#[derive(Resource, Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Theme {
    /// Name of its file.
    #[serde(skip)]
    pub id: String,
    #[serde(default)]
    pub style: Style,
    pub ground: Ground,
    pub field: Field,
    pub edge: Edge,
    pub outside: Outside,
    pub light: Light,
    pub air: Air,
    pub music: Music,
    pub stage: Stage,
}

/// Names of all maps in alphabetical order.
pub fn list() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(assets().join("themes"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|f| f.path())
        .filter(|p| p.extension().is_some_and(|e| e == "toml"))
        .filter_map(|p| Some(p.file_stem()?.to_string_lossy().into_owned()))
        .collect();
    names.sort();
    names
}

impl Theme {
    pub fn load(id: &str) -> Result<Self, String> {
        let path = assets().join("themes").join(format!("{id}.toml"));
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut t: Self = toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        t.id = id.into();
        t.check_lists()
            .map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(t)
    }

    fn check_lists(&self) -> Result<(), &'static str> {
        let lists = [
            &self.ground.even,
            &self.ground.odd,
            &self.field.pillars,
            &self.field.boxes,
            &self.field.eggs,
            &self.edge.walls,
            &self.edge.corners,
            &self.outside.ground,
            &self.outside.near,
            &self.outside.far,
            &self.air.drift,
            &self.air.cheer,
        ];
        if lists.iter().any(|l| l.is_empty()) {
            return Err("a model list is empty");
        }
        if self.stage.menu.is_empty() {
            return Err("stage.menu needs a pedestal");
        }
        if self.stage.podium.is_empty() {
            return Err("stage.podium needs a pedestal");
        }
        Ok(())
    }

    /// Every model of the map with the ways it is drawn and its quarter turns.
    pub fn models(&self) -> Vec<(&str, Look, i32)> {
        let plan: [(&[String], &[(Look, i32)]); 11] = [
            (&self.ground.even, &[(Look::FLOOR, 4)]),
            (&self.ground.odd, &[(Look::FLOOR, 4)]),
            (&self.outside.ground, &[(Look::FLOOR, 4)]),
            (&self.field.pillars, &[(Look::STILL, 1)]),
            (&self.field.boxes, &[(Look::STILL, 4), (Look::LIVE, 1)]),
            (&self.field.eggs, &[(Look::LIVE, 1)]),
            (&self.field.thorns, &[(Look::LIVE, 1), (Look::LIGHT, 1)]),
            (&self.edge.walls, &[(Look::STILL, 4)]),
            (&self.edge.corners, &[(Look::STILL, 4)]),
            (&self.outside.near, &[(Look::WILD, 4)]),
            (&self.outside.far, &[(Look::WILD, 4)]),
        ];
        plan.into_iter()
            .flat_map(|(names, looks)| {
                names
                    .iter()
                    .filter(|n| !n.is_empty())
                    .flat_map(move |n| looks.iter().map(move |l| (n.as_str(), l.0, l.1)))
            })
            .collect()
    }
    /// Names of models that are used but have no file.
    pub fn missing(&self, kit: &Kit) -> Vec<String> {
        let broken = self.field.boxes.iter().chain(&self.field.eggs);
        let stage = self.stage.menu.iter().chain(&self.stage.podium);
        self.models()
            .iter()
            .map(|m| m.0.to_owned())
            .chain(broken.map(|b| format!("break_{b}")))
            .chain(self.air.drift.iter().chain(&self.air.cheer).cloned())
            .chain(stage.map(|p| p.model.clone()))
            .chain([self.outside.low.clone()])
            .filter(|n| !kit.library.models.contains_key(n))
            .collect()
    }
}

/// Take up the map that is chosen in the menu, and its light.
#[allow(clippy::too_many_arguments)]
pub fn follow(
    s: Res<Session>,
    mut theme: ResMut<Theme>,
    mut kit: ResMut<Kit>,
    mut meshes: ResMut<Assets<Mesh>>,
    glow: Res<Glow>,
    mut cubes: ResMut<Assets<Cubes>>,
    mut back: ResMut<ClearColor>,
    mut sun: Query<&mut Transform, With<DirectionalLight>>,
    mut last: Local<Option<(String, bool)>>,
) {
    let staged =
        s.phase == crate::session::Phase::Menu || s.page() == Some(crate::menu::Page::Result);
    if last
        .as_ref()
        .is_some_and(|(id, menu)| id == &s.map && staged == *menu)
    {
        return;
    }
    *last = Some((s.map.clone(), staged));
    if theme.id != s.theme_id() {
        match Theme::load(s.theme_id()) {
            Ok(t) if t.missing(&kit).is_empty() => *theme = t,
            Ok(t) => {
                let names = t.missing(&kit).join(", ");
                return bomber_protocol::report(&format!("Map {}: no model {names}", s.map));
            }
            Err(e) => return bomber_protocol::report(&e),
        }
    }
    let style = if staged { Style::Smooth } else { theme.style };
    kit.style = style;
    kit.warm(&mut meshes, &theme);
    let light = &theme.light;
    if let Some(mut material) = cubes.get_mut(&glow.material) {
        material.weather.shine(light);
    }
    let [r, g, b] = light.back;
    back.0 = Color::srgb_u8(r, g, b);
    for mut place in &mut sun {
        *place = Transform::default().looking_to(-light.sun, Vec3::Y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::voxel::Faces;

    #[test]
    fn a_stage_needs_both_pedestals() {
        let text = include_str!("../../assets/themes/jungle.toml");
        let mut theme: Theme = toml::from_str(text).unwrap();
        theme.check_lists().unwrap();
        let menu = std::mem::take(&mut theme.stage.menu);
        assert!(theme.check_lists().unwrap_err().contains("stage.menu"));
        theme.stage.menu = menu;
        theme.stage.podium.clear();
        assert!(theme.check_lists().unwrap_err().contains("stage.podium"));
    }

    #[test]
    fn the_letter_board_can_replace_dynamic_pieces_and_keep_the_cast() {
        let theme = include_str!("../../assets/themes/jungle.toml");
        let text = theme.replacen("style = \"smooth\"", "style = \"letters\"", 1);
        let spec: Theme = toml::from_str(&text).unwrap();
        assert_eq!(spec.style, Style::Letters);
        assert!(spec.style.custom_pieces());
        for model in crate::actors::CAST {
            assert_eq!(spec.style.for_model(model), Style::Pixel);
        }
        assert!(!Style::Smooth.custom_pieces() && !Style::Pixel.custom_pieces());
    }

    #[test]
    fn styles_switch_without_changing_the_board() {
        let smooth = Theme::load("jungle").unwrap();
        let pixel = Theme::load("jungle_pixel").unwrap();
        assert_eq!(smooth.style, Style::Smooth);
        assert_eq!(pixel.style, Style::Pixel);
        assert_eq!(smooth.models(), pixel.models());
        for actor in crate::actors::CAST {
            assert_eq!(smooth.style.for_model(actor), Style::Pixel);
        }
        let mut s = Session::with(
            bomber_core::Rules::default(),
            toml::from_str(include_str!("../../config/zh.toml")).unwrap(),
            vec![],
            4,
        );
        s.maps = list();
        s.pages.push((crate::menu::Page::Setup, 0));
        s.point(crate::menu::Row::Map);
        for _ in 0..s.maps.len() {
            if s.map == pixel.id {
                break;
            }
            s.key(KeyCode::ArrowRight, true, false);
            s.key(KeyCode::ArrowRight, false, false);
        }
        assert_eq!(s.map, pixel.id);
        assert_ne!(s.language["map_jungle"], s.language["map_jungle_pixel"]);
        s.point(crate::menu::Row::Begin);
        s.key(KeyCode::Enter, true, false);
        assert_ne!(s.phase, crate::session::Phase::Menu);
    }

    #[test]
    fn every_map_is_complete() {
        let kit = Kit::load().unwrap();
        let maps = list();
        assert!(maps.contains(&"jungle".to_owned()));
        for id in maps {
            let t = Theme::load(&id).unwrap();
            assert_eq!(t.missing(&kit), Vec::<String>::new(), "{id}");
            assert!(t.models().iter().any(|m| m.1.cut.faces == Faces::Front));
        }
    }
}
