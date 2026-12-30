//! Map files describe public geometry only. No shuffled contents enter the map.
use super::*;
use std::{fs, sync::LazyLock};

#[derive(Clone, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Features {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sorting: Vec<Point>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub grooves: Vec<Groove>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub curtains: Vec<Edge>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub letterpress: Option<Letterpress>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub screens: Vec<Screen>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lines: Vec<Edge>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cheese: Vec<Point>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shutters: Vec<Shutter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub breeze: Option<Breeze>,
    #[serde(skip)]
    pub wind_tick: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spikes: Vec<Spike>,
}

#[derive(Clone, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeatureState {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub screens: Vec<ScreenPose>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub breeze: Option<WindState>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spikes: Vec<SpikePose>,
}
impl Features {
    pub fn occupies(&self, p: Point) -> bool {
        self.spike(p) || self.reserved(p) || self.breeze.is_some_and(|b| b.anchors.contains(&p))
    }
    pub(super) fn reserved(&self, [x, y]: Point) -> bool {
        self.cheese.contains(&[x, y])
            || self.shutters.iter().any(|s| s.at == [x, y])
            || self.grooves.iter().any(|g| g.at == [x, y])
            || self.curtains.iter().any(|e| e.touches([x, y]))
            || self.lines.iter().any(|e| e.touches([x, y]))
            || self.screens.iter().any(|s| s.touches([x, y]))
            || self
                .letterpress
                .is_some_and(|tracks| tracks.contains([x, y]))
            || self
                .sorting
                .iter()
                .any(|&[a, b]| b == y && (x - a).abs() <= 2)
    }
    pub fn state(&self) -> FeatureState {
        FeatureState {
            breeze: self.wind(),
            spikes: self
                .spikes
                .iter()
                .map(|s| SpikePose {
                    at: s.at,
                    push: s.push,
                })
                .collect(),
            screens: self
                .screens
                .iter()
                .map(|s| ScreenPose {
                    dir: s.dir,
                    left: s.left,
                })
                .collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Map {
    pub id: String,
    pub theme: String,
    pub wide: bool,
    pub layout: Vec<String>,
    pub features: Features,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goal: Option<Goal>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    theme: String,
    boards: Vec<Board>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Board {
    layout: Vec<String>,
    boxes: usize,
    egg_pairs: usize,
    egg_zone: [i32; 4],
    per_half: Vec<usize>,
    #[serde(default)]
    features: Features,
    #[serde(default)]
    goal: Option<Goal>,
}

const ORIGINAL: &str = include_str!("../../config/maps/jungle.toml");
static JUNGLE: LazyLock<Map> = LazyLock::new(|| {
    let file: File = toml::from_str(ORIGINAL).unwrap();
    Map {
        id: "jungle".into(),
        theme: file.theme,
        wide: false,
        layout: file.boards[0].layout.clone(),
        features: Features::default(),
        goal: None,
    }
});

impl Default for Map {
    fn default() -> Self {
        JUNGLE.clone()
    }
}

impl Map {
    // Preserve protocol 1 and the original replay checksum byte for byte.
    pub(crate) fn is_original(&self) -> bool {
        self == &*JUNGLE
    }
    pub(crate) fn validate(&self, r: &Rules) -> Result<(), String> {
        let (w, h) = (r.width, r.height);
        if !(7..=31).contains(&w)
            || !(5..=31).contains(&h)
            || w % 2 == 0
            || h % 2 == 0
            || self.layout.len() != h as usize
            || self.layout.iter().any(|row| row.len() != w as usize)
        {
            return Err("Expected an odd rectangular layout".into());
        }
        let cells: Vec<_> = self.layout.iter().flat_map(|s| s.bytes()).collect();
        self.features.validate_grooves(w, h, &cells)?;
        Edge::validate_all(&self.features.curtains, w, h, &cells)?;
        self.features.validate_lines(w, h, &cells)?;
        self.features.validate_screens(w, h, &cells)?;
        if let Some(tracks) = self.features.letterpress {
            tracks.validate(w, h, &cells)?;
        }
        for &[x, y] in &self.features.sorting {
            if !(2..w - 2).contains(&x)
                || !(1..h - 1).contains(&y)
                || &cells[(y * w + x - 2) as usize..=(y * w + x + 2) as usize] != b"_#_#_"
                || cells[((y - 1) * w + x) as usize] != b'_'
                || cells[((y + 1) * w + x) as usize] != b'_'
                || !self.features.sorting.contains(&[w - x - 1, h - y - 1])
            {
                return Err("A sorting lane needs two counters and open side aisles".into());
            }
        }
        let mid = cells.len() / 2;
        if !cells.iter().eq(cells.iter().rev())
            || !cells.iter().all(|c| b"_.#+EG~".contains(c))
            || !(b"E_".contains(&cells[mid]) || self.split_river() && cells[mid] == b'~')
            || cells
                .iter()
                .enumerate()
                .any(|(i, &c)| i != mid && c == b'E')
            || [0, 1, w as usize].iter().any(|&i| cells[i] != b'_')
        {
            return Err("Check the symbols, symmetry, center and starts".into());
        }
        self.check_goal(r, &cells)?;
        if !self.split_river() {
            water::check_shores(w, h, &cells)?;
        }
        self.features.validate_bricks(w, h, &cells)?;
        self.features.validate_breeze(w, h, &cells)?;
        self.features.validate_spikes(w, h, &cells)?;
        let [l, t, right, b] = r.egg_zone;
        let mut forced = 0;
        let mut candidates = 0;
        let mut special = 0;
        let mut starters = 0;
        for (i, &c) in cells[..mid].iter().enumerate() {
            let (x, y) = (i as i32 % w, i as i32 / w);
            if c == b'G' {
                starters += 1;
                forced += 1;
            } else if c == b'+' {
                forced += 1;
            } else if c == b'.' {
                candidates += 1;
                special += usize::from((l..=right).contains(&x) && (t..=b).contains(&y));
            }
        }
        let pairs = r.boxes / 2;
        if starters > 0
            && !r
                .drops
                .iter()
                .zip(&r.per_half)
                .any(|(&k, &n)| k == Kind::Bomb && n >= starters)
        {
            return Err("Insufficient capacity pickups for the starting pairs".into());
        }
        if r.boxes % 2 != 0
            || pairs > candidates + forced
            || r.egg_pairs > special
            || forced + r.egg_pairs > pairs
            || r.per_half
                .iter()
                .try_fold(0usize, |a, &n| a.checked_add(n))
                .is_none_or(|n| n < r.egg_pairs + starters || n > pairs)
        {
            return Err("Box, guaranteed pair or pickup count does not fit the layout".into());
        }
        Ok(())
    }
}
impl Rules {
    pub fn map_id(&self) -> &str {
        &self.map.id
    }
    pub fn wide(&self) -> bool {
        self.map.wide
    }

    /// Replace only the board. Keep menu settings, physics and timing intact.
    pub fn select_map(&mut self, id: &str, wide: bool) -> Result<(), String> {
        if id == "mosaic" {
            return self.select_mosaic(0);
        }
        if id.starts_with("custom_") {
            return self.apply_blueprint(id, &workshop::load(id)?);
        }
        let id = if id == "jungle_pixel" { "jungle" } else { id };
        if id.is_empty()
            || !id
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
        {
            return Err("Invalid map name".into());
        }
        let path = format!("config/maps/{id}.toml");
        let text = match fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) if id == "jungle" && e.kind() == std::io::ErrorKind::NotFound => ORIGINAL.into(),
            Err(e) => return Err(format!("{path}: {e}")),
        };
        self.apply_map(id, wide, &text)
            .map_err(|e| format!("{path}: {e}"))
    }
    pub(crate) fn apply_map(&mut self, id: &str, wide: bool, text: &str) -> Result<(), String> {
        let file: File = toml::from_str(text).map_err(|e| e.to_string())?;
        let wide = wide && file.boards.len() > 1;
        let b = file
            .boards
            .into_iter()
            .nth(usize::from(wide))
            .ok_or("No board")?;
        let mut r = self.clone();
        r.width = b.layout.first().ok_or("Empty board")?.len() as i32;
        r.height = b.layout.len() as i32;
        r.spawns = vec![[0, 0], [r.width - 1, r.height - 1]];
        r.boxes = b.boxes;
        r.egg_pairs = b.egg_pairs;
        r.egg_zone = b.egg_zone;
        r.per_half = b.per_half;
        r.map = Map {
            id: id.into(),
            theme: file.theme,
            wide,
            layout: b.layout,
            features: b.features,
            goal: b.goal,
        };
        r.apply_goal_settings();
        r.validate()?;
        *self = r;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_digest_and_pixel_alias() {
        let mut r = Rules::default();
        r.select_map("jungle_pixel", true).unwrap();
        assert_eq!(r, Rules::default());
        r.eggs = false;
        assert_eq!(r.digest(), 0xf68e9bf9d7ffbf87);
        assert!(!toml::to_string(&r).unwrap().contains("layout"));
        assert!(r.select_map("../rules", false).is_err());
    }

    fn empty_board(w: usize, h: usize) -> String {
        let layout = vec!["_".repeat(w); h];
        format!(
            "[[boards]]\nlayout={layout:?}\nboxes=0\negg_pairs=0\negg_zone=[0,0,0,0]\nper_half=[0,0,0]\n"
        )
    }

    #[test]
    fn two_sizes_share_one_map_and_shrink_to_the_same_center() {
        let raw = format!("theme='test'\n{}{}", empty_board(11, 9), empty_board(17, 9));
        let mut r = Rules {
            shrink: true,
            ..Default::default()
        };
        for (wide, width) in [(true, 17), (false, 11)] {
            r.apply_map("test", wide, &raw).unwrap();
            assert_eq!(r.spawns, [[0, 0], [width - 1, 8]]);
            assert_eq!(r.wide(), wide);
            assert!(r.shrink);
            let w = World::new(r.clone(), 17, 1);
            assert_eq!(w.at(w.players[0].pos), [width - 1, 8]);
            let mut grown = std::collections::BTreeSet::new();
            for pair in w.growth.chunks_exact(2) {
                let (time, [x, y]) = pair[0];
                assert_eq!(pair[1], (time, [width - 1 - x, 8 - y]));
                assert!(time < r.limit());
                assert!((x - width / 2).abs() > 2 || (y - 4).abs() > 1);
                assert!(grown.insert([x, y]) && grown.insert(pair[1].1));
            }
            assert_eq!(grown.len(), (width * 9 - 15) as usize);
        }
        r.select_map("jungle", false).unwrap();
        assert_eq!(
            r,
            Rules {
                shrink: true,
                ..Default::default()
            }
        );
    }

    #[test]
    fn bad_files_do_not_partly_change_the_game() {
        let mut r = Rules::default();
        for bad in [
            ORIGINAL.replace("80", "200"),
            ORIGINAL.replace("..__", ".._#"),
            ORIGINAL.replace("E", "#"),
            ORIGINAL.replace("4, 4, 3", "0, 0, 0"),
            format!("theme='test'\n{}", empty_board(12, 9)),
        ] {
            assert!(r.apply_map("test", false, &bad).is_err());
            assert_eq!(r, Rules::default());
        }
    }
}
