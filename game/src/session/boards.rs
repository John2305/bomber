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
    // Put the complete demonstration next to its procedural counterpart.
    // Preferences and replays store IDs, so an older selection still opens.
    names.sort_by_key(|name| match name.as_str() {
        "jungle" => 0,
        "jungle_pixel" => 1,
        "windsock" => 2,
        "mosaic" => 3,
        _ => 4,
    });
    let mut out = vec![];
    for id in names {
        let mut r = base.clone();
        if r.select_map(&id, false).is_err()
            || r.map.goal.is_some()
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
    if out.iter().any(|id| id == "mosaic") {
        out.extend(bomber_core::workshop::installed());
    }
    out
}

impl Session {
    pub(crate) fn check_board_models(&mut self, kit: &crate::scene::Kit) {
        let complete =
            |id: &str| crate::theme::Theme::load(id).is_ok_and(|t| t.missing(kit).is_empty());
        self.maps.retain(|name| {
            let (id, _) = split(name);
            complete(if bomber_core::mosaic::custom_id(id) {
                "mosaic"
            } else {
                id
            })
        });
        if self.playback || self.phase != Phase::Menu || self.maps.is_empty() {
            return;
        }
        // Objective arenas are deliberately excluded from the classic gallery.
        let available = if self.world.rules.map.goal.is_some() {
            complete(self.theme_id())
        } else {
            self.maps.contains(&self.map)
        };
        if !available {
            let fallback = self.maps[0].clone();
            if let Err(e) = self.select_map(&fallback, false) {
                report(&e)
            }
        }
    }

    pub(crate) fn switch_mode(&mut self, delta: isize) -> Result<(), String> {
        let at = match self.map.as_str() {
            "treasure" => 1,
            "sweep" => 2,
            _ => 0,
        };
        match (at + delta).rem_euclid(3) {
            1 => self.select_map("treasure", false),
            2 => self.select_map("sweep", false),
            _ => {
                let board = self.settings.last.board.clone();
                let selected = if self.maps.contains(&board) {
                    &board
                } else {
                    "jungle"
                };
                self.select_map(selected, false)?;
                self.random_map = board == "random" && !self.maps.is_empty();
                Ok(())
            }
        }
    }
    pub fn chosen_map(&self) -> &str {
        if self.random_map { "random" } else { &self.map }
    }
    // The registry keeps both layout IDs for saved games and replays.
    // The gallery shows just one card per map.
    pub fn map_cards(&self) -> impl DoubleEndedIterator<Item = &str> {
        self.maps
            .iter()
            .map(String::as_str)
            .filter(|id| !split(id).1)
    }
    pub(crate) fn sizes(&self, index: usize) -> Option<(&str, Option<&str>)> {
        let id = self.map_cards().nth(index)?;
        let wide = self
            .maps
            .iter()
            .map(String::as_str)
            .find(|name| split(name) == (id, true));
        Some((id, wide))
    }
    pub fn map_index(&self) -> usize {
        if self.random_map {
            self.map_cards().count()
        } else {
            self.map_cards()
                .position(|m| m == split(&self.map).0)
                .unwrap_or(0)
        }
    }
    pub fn choose_index(&mut self, index: usize) -> Result<(), String> {
        if let Some((name, wide)) = self.sizes(index) {
            let id = if self.page() == Some(Page::Maps) && self.preview_wide {
                wide.unwrap_or(name)
            } else {
                name
            }
            .to_owned();
            self.select_map(&id, false)
        } else if index == self.map_cards().count() && !self.maps.is_empty() {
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
        // Draw the card first so two sizes don't double its chances.
        // The random card draws published arenas. Player drawings and the
        // generator each have their own opt-in card.
        let regular = self
            .map_cards()
            .enumerate()
            .filter_map(|(i, name)| (name != "mosaic" && !name.starts_with("custom_")).then_some(i))
            .collect::<Vec<_>>();
        let count = regular.len();
        let bits = x ^ (x >> 31);
        let start = (bits as usize) % count.max(1);
        for n in 0..count {
            let i = regular[(start + n) % count];
            let (id, wide) = self.sizes(i).unwrap();
            let name = if bits >> 63 == 1 {
                wide.unwrap_or(id)
            } else {
                id
            }
            .to_owned();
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
        let id = if bomber_core::mosaic::custom_id(id) {
            "mosaic"
        } else {
            id
        };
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
        if r.map.goal.is_some() {
            self.classic_options(&mut r);
        }
        if let Err(error) = self.prepare_map(&mut r) {
            self.map = old;
            return Err(error);
        }
        if self.world.rules.map.goal.is_none() && r.map.goal.is_some() {
            self.keep_classic(old);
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
        let n = s
            .maps
            .iter()
            .filter(|id| *id != "mosaic" && !id.starts_with("custom_"))
            .count();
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
            assert_ne!(s.map, "mosaic");
            assert!(!s.map.starts_with("custom_"));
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
    fn browsing_a_second_size_keeps_the_map_and_random_card_in_order() {
        use KeyCode::*;
        let mut s = Session::with(Rules::default(), Labels::new(), vec![], 19);
        s.maps = ["jungle", "rooftops", "rooftops_wide", "shadow_theatre"]
            .map(String::from)
            .to_vec();
        s.open(Page::Setup);
        s.point(Row::Map);
        s.page_key(Enter);
        assert_eq!(s.rows(Page::Maps).len(), 4);
        s.page_key(ArrowRight);
        s.page_key(ArrowDown);
        assert_eq!(s.sizes(1), Some(("rooftops", Some("rooftops_wide"))));
        assert_eq!(s.pages.last(), Some(&(Page::Maps, 1)));
        assert!(s.preview_wide);
        s.page_key(ArrowRight);
        assert_eq!(s.sizes(2), Some(("shadow_theatre", None)));
        s.page_key(ArrowRight);
        assert_eq!(s.sizes(3), None);
        s.page_key(Escape);
        assert_eq!(s.chosen_map(), "jungle");
        s.page_key(Enter);
        assert!(!s.preview_wide);
        assert_eq!(s.pages.last(), Some(&(Page::Maps, 0)));
    }

    #[test]
    #[ignore = "needs installed config/maps and assets"]
    fn objectives_keep_the_classic_pool_and_preferences_across_restarts() {
        use KeyCode::*;
        let kit = crate::scene::Kit::load().unwrap();
        for board in ["windsock", "random", "rooftops_wide"] {
            let mut s = Session::with(Rules::default(), Labels::new(), vec![], 37);
            s.maps = installed(&s.world.rules);
            assert!(
                !s.maps
                    .iter()
                    .any(|id| matches!(id.as_str(), "treasure" | "sweep"))
            );
            if board == "random" {
                s.random_map = true;
            } else {
                s.select_map(board, false).unwrap();
            }
            s.world.rules.minutes = 5;
            s.world.rules.shrink = true;
            s.world.rules.eggs = true;
            s.open(Page::Setup);
            s.point(Row::Begin);
            s.page_key(ArrowUp);
            assert_eq!(s.row(), Some(Row::Map));
            s.page_key(ArrowUp);
            for (id, key) in [("treasure", ArrowRight), ("sweep", Enter)] {
                s.page_key(key);
                assert_eq!(s.chosen_map(), id);
                assert_eq!(s.row(), Some(Row::Mode));
                assert!(s.world.objective.is_some());
                assert!(!s.rows(Page::Setup).contains(&Row::Map));
                let r = &s.world.rules;
                assert_eq!((r.minutes, r.shrink, r.eggs), (3, false, false));
                assert_eq!(s.settings.last.board, board);
                assert_eq!(s.settings.last.mode.as_deref(), Some(id));
                let mut t = Session::with(Rules::default(), Labels::new(), vec![], 38);
                t.maps = s.maps.clone();
                t.settings = toml::from_str(&toml::to_string(&s.settings).unwrap()).unwrap();
                t.restore();
                t.check_board_models(&kit);
                assert_eq!(t.chosen_map(), id);
                t.remember();
                assert_eq!(t.settings.last.mode.as_deref(), Some(id));
                assert_eq!(t.settings.last.board, board);
                s = t;
                s.open(Page::Setup);
                s.point(Row::Mode);
            }
            s.page_key(ArrowRight);
            assert_eq!(s.row(), Some(Row::Mode));
            assert_eq!(s.chosen_map(), board);
            assert_eq!(s.settings.last.mode, None);
            assert!(s.world.objective.is_none());
            let r = &s.world.rules;
            assert_eq!((r.minutes, r.shrink, r.eggs), (5, true, true));
            s.page_key(ArrowDown);
            assert_eq!(s.row(), Some(Row::Map));
        }
    }

    #[test]
    #[ignore = "needs installed config/maps and assets"]
    fn installed_sizes_share_one_card_and_only_confirm_changes_the_match() {
        use KeyCode::*;
        let mut s = Session::with(Rules::default(), Labels::new(), vec![], 19);
        s.maps = installed(&s.world.rules);
        let index = s.map_cards().position(|id| id == "rooftops").unwrap();
        assert_eq!(s.sizes(index), Some(("rooftops", Some("rooftops_wide"))));
        assert!(!s.map_cards().any(|id| id.ends_with("_wide")));
        assert_eq!(s.rows(Page::Maps).len(), s.map_cards().count() + 1);
        s.select_map("rooftops", false).unwrap();
        s.remember();
        s.open(Page::Setup);
        s.point(Row::Map);
        s.page_key(Enter);
        assert_eq!(s.pages.last(), Some(&(Page::Maps, index)));
        s.page_key(ArrowDown);
        assert!(s.preview_wide);
        assert_eq!(s.snapshot().size, [11, 9]);
        s.page_key(Escape);
        assert_eq!(s.settings.last.board, "rooftops");
        assert_eq!(s.chosen_map(), "rooftops");
        s.page_key(Enter);
        assert!(!s.preview_wide);
        s.page_key(KeyW);
        s.page_key(ArrowRight);
        s.page_key(ArrowLeft);
        s.page_key(Enter);
        assert_eq!(s.row(), Some(Row::Begin));
        assert_eq!(s.map_index(), index);
        assert_eq!(s.chosen_map(), "rooftops_wide");
        assert_eq!(s.settings.last.board, "rooftops_wide");
        assert_eq!(s.theme_id(), "rooftops");
        assert_eq!(s.snapshot().size, [17, 9]);
        let mut reopened = Session::with(Rules::default(), Labels::new(), vec![], 20);
        reopened.maps = s.maps.clone();
        reopened.settings = s.settings.clone();
        reopened.restore();
        assert_eq!(reopened.snapshot().size, [17, 9]);
        reopened.open(Page::Setup);
        reopened.point(Row::Map);
        reopened.page_key(Enter);
        assert!(reopened.preview_wide);
        reopened.page_key(ArrowUp);
        reopened.page_key(Enter);
        assert_eq!(reopened.snapshot().size, [11, 9]);
        assert_eq!(reopened.settings.last.board, "rooftops");
        assert_eq!(reopened.map_index(), index);
        let mut drawn = std::collections::BTreeSet::new();
        for seed in 0..256 {
            reopened.seed = seed;
            reopened.draw_map().unwrap();
            assert_eq!(reopened.chosen_map(), "random");
            drawn.insert(reopened.map.clone());
        }
        assert!(drawn.contains("rooftops"));
        assert!(drawn.contains("rooftops_wide"));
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
