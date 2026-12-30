//! A drawing contains public geometry only. It travels with generated boards
//! so replays never depend on a future shuffle or a file in the player's folder.
use super::*;
use std::sync::LazyLock;
mod generate;
#[cfg(test)]
mod tests;

pub const SIZES: [Point; 3] = [[11, 9], [13, 11], [17, 9]];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Blueprint {
    pub layout: Vec<String>,
    #[serde(default, skip_serializing_if = "is_plain")]
    pub features: Features,
}

fn is_plain(f: &Features) -> bool {
    f == &Features::default()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Recipe {
    pillars: [usize; 2],
    water: [usize; 2],
    boxes: [usize; 2],
    pickups: usize,
}

static RECIPE: LazyLock<Result<Recipe, String>> = LazyLock::new(|| {
    let raw = match std::fs::read_to_string("config/mosaic.toml") {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            include_str!("../../config/mosaic.toml").to_owned()
        }
        Err(e) => return Err(e.to_string()),
    };
    let recipe: Recipe = toml::from_str(&raw).map_err(|e| format!("config/mosaic.toml: {e}"))?;
    if [recipe.pillars, recipe.water, recipe.boxes]
        .iter()
        .any(|&[min, max]| min > max || max > 100)
        || !(1..=71).contains(&recipe.pickups)
    {
        return Err("Invalid density in config/mosaic.toml".into());
    }
    Ok(recipe)
});

fn recipe() -> Result<&'static Recipe, String> {
    RECIPE.as_ref().map_err(Clone::clone)
}

pub fn custom_id(id: &str) -> bool {
    id.strip_prefix("custom_").is_some_and(|name| {
        (1..=48).contains(&name.len())
            && !name.ends_with("_wide")
            && name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
    })
}

impl Blueprint {
    pub fn size(&self) -> Point {
        [
            self.layout.first().map_or(0, String::len) as i32,
            self.layout.len() as i32,
        ]
    }

    pub fn generate(seed: u64) -> Result<Self, String> {
        generate::draw(seed, recipe()?)
    }

    fn check(&self) -> Result<(), String> {
        let [w, h] = self.size();
        if !SIZES.contains(&[w, h])
            || self
                .layout
                .iter()
                .any(|row| row.len() != w as usize || !row.bytes().all(|b| b"_#+EG~".contains(&b)))
        {
            return Err("A drawing must use a supported size and fixed tiles".into());
        }
        let f = &self.features;
        if [
            f.sorting.len(),
            f.grooves.len(),
            f.lines.len(),
            f.screens.len(),
            f.curtains.len(),
            f.cheese.len(),
            f.shutters.len(),
            f.spikes.len(),
        ]
        .into_iter()
        .any(|len| len > (w * h) as usize)
            || f.sorting
                .iter()
                .enumerate()
                .any(|(i, p)| f.sorting[..i].contains(p))
        {
            return Err("Too many features or a repeated lane".into());
        }
        Ok(())
    }
}

impl Rules {
    /// Call before constructing the world, starting drivers or recording.
    pub fn prepare_round(&mut self, seed: u64) -> Result<(), String> {
        if self.map_id() == "mosaic" {
            self.select_mosaic(seed)?;
        }
        Ok(())
    }

    pub fn select_mosaic(&mut self, seed: u64) -> Result<(), String> {
        self.apply_blueprint("mosaic", &Blueprint::generate(seed)?)
    }

    pub fn blueprint(&self) -> Option<Blueprint> {
        (self.map_id() == "mosaic" || custom_id(self.map_id())).then(|| Blueprint {
            layout: self.map.layout.clone(),
            features: self.map.features.clone(),
        })
    }

    /// Use fixed crates so a drawing and its first playable frame agree.
    /// Never take a path, a theme name or physics values from a drawing.
    pub fn apply_blueprint(&mut self, id: &str, board: &Blueprint) -> Result<(), String> {
        if id != "mosaic" && !custom_id(id) {
            return Err("Unexpected drawing id".into());
        }
        board.check()?;
        let [w, h] = board.size();
        let mut r = self.clone();
        r.width = w;
        r.height = h;
        r.spawns = vec![[0, 0], [w - 1, h - 1]];
        r.boxes = board
            .layout
            .iter()
            .flat_map(|s| s.bytes())
            .filter(|&b| matches!(b, b'+' | b'G'))
            .count();
        r.egg_pairs = 0;
        r.egg_zone = [0, 0, w - 1, h - 1];
        if r.drops.is_empty() {
            return Err("Empty pickup list".into());
        }
        let count = ((recipe()?.pickups * (w * h) as usize + 71) / 143).min(r.boxes / 2);
        r.per_half = (0..r.drops.len())
            .map(|i| count / r.drops.len() + usize::from(i < count % r.drops.len()))
            .collect();
        r.map = Map {
            id: id.into(),
            theme: "mosaic".into(),
            wide: false,
            layout: board.layout.clone(),
            features: board.features.clone(),
            goal: None,
        };
        r.validate()?;
        if let Some(problem) = access::issues(&r.map.layout, &r.map.features).first() {
            return Err(format!("{:?} at {:?}", problem.kind, problem.at));
        }
        *self = r;
        Ok(())
    }
}
