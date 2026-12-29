//! Tie an installed theme to a validated board. A skin can share rules and
//! two layouts can share the same models.
use super::*;

pub fn choice(r: &Rules) -> String {
    if r.wide() {
        format!("{}_wide", r.map_id())
    } else {
        r.map_id().into()
    }
}

fn split(id: &str) -> (&str, bool) {
    id.strip_suffix("_wide")
        .map_or((id, false), |key| (key, true))
}

pub fn installed(base: &Rules) -> Vec<String> {
    let mut names = crate::theme::list();
    names.sort_by_key(|name| match name.as_str() {
        "jungle" => 0,
        "jungle_pixel" => 1,
        _ => 2,
    });
    let mut out = vec![];
    for id in names {
        let mut r = base.clone();
        if r.select_map(&id, false).is_err()
            || (id != "jungle_pixel" && r.map.theme != id)
            || crate::theme::Theme::load(&id).is_err()
        {
            continue;
        }
        out.push(id.clone());
        if r.select_map(&id, true).is_ok() && r.wide() {
            out.push(choice(&r))
        }
    }
    out
}

impl Session {
    pub fn chosen_map(&self) -> &str {
        if self.random_map { "random" } else { &self.map }
    }
    pub fn map_index(&self) -> usize {
        if self.random_map {
            self.maps.len()
        } else {
            self.maps.iter().position(|m| *m == self.map).unwrap_or(0)
        }
    }
    pub fn choose_index(&mut self, index: usize) -> Result<(), String> {
        if let Some(name) = self.maps.get(index).cloned() {
            self.select_map(&name, false)
        } else if index == self.maps.len() && !self.maps.is_empty() {
            self.random_map = true;
            self.error = None;
            Ok(())
        } else {
            Err("No playable boards found".into())
        }
    }
    pub(super) fn draw_map(&mut self) -> Result<(), String> {
        // SplitMix64 separates nearby match seeds without advancing gameplay RNG.
        let mut x = self.seed.wrapping_add(0x9e3779b97f4a7c15);
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
        let start = ((x ^ (x >> 31)) as usize) % self.maps.len().max(1);
        for n in 0..self.maps.len() {
            let i = (start + n) % self.maps.len();
            let name = self.maps[i].clone();
            if self.set_board(&name, false).is_ok() {
                self.random_map = true;
                return Ok(());
            }
        }
        Err("No playable boards found".into())
    }
    pub fn theme_id(&self) -> &str {
        if self.map == "jungle_pixel" {
            "jungle_pixel"
        } else {
            &self.world.rules.map.theme
        }
    }
    pub(super) fn prepare_map(&self, rules: &mut Rules) -> Result<(), String> {
        let (id, wide) = split(&self.map);
        rules.select_map(id, wide)?;
        if rules.wide() != wide || (id != "jungle_pixel" && rules.map.theme != id) {
            return Err(format!("Unavailable board {}", self.map));
        }
        crate::theme::Theme::load(id)?;
        Ok(())
    }
    /// Change the selection and geometry together, before any driver starts.
    pub fn select_map(&mut self, id: &str, wide: bool) -> Result<(), String> {
        if self.phase != Phase::Menu || self.playback {
            return Err("Choose a board in the menu".into());
        }
        self.set_board(id, wide)
    }
    // The rematch button can draw a new board while the old result is still up.
    fn set_board(&mut self, id: &str, wide: bool) -> Result<(), String> {
        let wanted = if wide {
            format!("{id}_wide")
        } else {
            id.to_owned()
        };
        let old = std::mem::replace(&mut self.map, wanted);
        let mut r = self.world.rules.clone();
        if let Err(error) = self.prepare_map(&mut r) {
            self.map = old;
            return Err(error);
        }
        self.world = Arena::new(r, self.seed, 0);
        self.previous = self.world.clone();
        self.serial += 1;
        self.random_map = false;
        self.error = None;
        Ok(())
    }
}

#[cfg(test)]
mod checks {
    use super::*;
    #[test]
    fn skin_is_independent_of_rules_and_unknown_boards_leave_no_state() {
        let mut s = Session::with(
            Rules::default(),
            toml::from_str(include_str!("../../../config/zh.toml")).unwrap(),
            vec![],
            7,
        );
        let digest = s.world.rules.digest();
        let installed = installed(&s.world.rules);
        assert!(installed.starts_with(&["jungle".into(), "jungle_pixel".into()]));
        s.select_map("jungle_pixel", false).unwrap();
        assert_eq!(s.world.rules.digest(), digest);
        assert!(s.select_map("unknown", false).is_err());
        assert!(s.select_map("jungle", true).is_err());
        assert_eq!(s.theme_id(), "jungle_pixel");
        assert_eq!(s.world.rules.map_id(), "jungle");
        assert_eq!(s.snapshot().features, s.world.features);
    }

    #[test]
    fn browse_cancel_choose_and_draw_without_mutating_the_pool() {
        use KeyCode::*;
        let mut s = Session::with(
            Rules::default(),
            toml::from_str(include_str!("../../../config/zh.toml")).unwrap(),
            vec![],
            1,
        );
        s.maps = installed(&s.world.rules);
        let n = s.maps.len();
        s.open(Page::Setup);
        s.point(Row::Map);
        s.page_key(Enter);
        s.page_key(ArrowLeft);
        s.page_key(Escape);
        assert_eq!(s.chosen_map(), "jungle");
        s.page_key(Enter);
        s.page_key(ArrowLeft);
        s.page_key(Enter);
        assert_eq!(s.chosen_map(), "random");
        let mut seen = std::collections::BTreeSet::new();
        for seed in 0..256 {
            s.seed = seed;
            s.draw_map().unwrap();
            assert_eq!(s.chosen_map(), "random");
            assert!(s.maps.contains(&s.map));
            seen.insert(s.map.clone());
        }
        assert_eq!(seen.len(), n);
        s.phase = Phase::Over;
        s.again();
        assert_eq!(s.phase, Phase::Loading);
        assert_eq!(s.chosen_map(), "random");
        s.to_menu();
        s.point(Row::Map);
        s.page_key(ArrowRight);
        assert_eq!(s.chosen_map(), "jungle");
    }

    #[test]
    fn the_camera_and_light_field_fit_the_board() {
        for size in [[11, 9], [13, 11], [17, 9]] {
            for aspect in [3. / 4., 4. / 3., 1.67, 16. / 9., 21. / 9.] {
                let frame = crate::scene::Frame::field(size, aspect);
                let height = frame.height.max(frame.width / aspect);
                let width = height * aspect;
                assert!(width >= size[0] as f32 + 2.);
                assert!(height > (size[1] as f32 + 2.) * frame.pitch.to_radians().sin());
                assert!(crate::shade::covers(size));
                let half_screen = width * 12.;
                if crate::scene::beside(aspect) {
                    let gauge = crate::interface::side_center(size[0], half_screen);
                    assert!(gauge - 34. >= (size[0] + 2) as f32 * 12. + 3.);
                    assert!(gauge + 34. <= half_screen - 3.);
                } else {
                    assert!(half_screen >= 84. + 80. + 32. + 4.);
                }
            }
        }
    }
}
