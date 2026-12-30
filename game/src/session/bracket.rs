//! Deterministic tournament scheduling. Player IDs are indices in the entry list.
use std::collections::VecDeque;

#[derive(Clone, Debug, Default)]
pub(crate) struct Bracket {
    rows: Vec<Standing>,
    pending: VecDeque<[usize; 2]>,
    // In a cup, surviving players keep their original positions in the draw.
    survivors: Option<Vec<usize>>,
    played: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Standing {
    pub player: usize,
    pub rank: usize,
    pub wins: u32,
    pub draws: u32,
    pub losses: u32,
    pub won: u32,
    pub lost: u32,
}

impl Standing {
    fn scored(mut self, won: u32, lost: u32) -> Result<Self, String> {
        self.won = self.won.checked_add(won).ok_or("Round total overflow")?;
        self.lost = self.lost.checked_add(lost).ok_or("Round total overflow")?;
        self.wins += u32::from(won > lost);
        self.draws += u32::from(won == lost);
        self.losses += u32::from(won < lost);
        Ok(self)
    }

    // Stored rank is zero for active entrants. Players eliminated in the
    // same round share a place regardless of their scores or first-round byes.
    fn order(&self) -> (usize, i64, i64, i64) {
        let won = i64::from(self.won);
        if self.rank == 0 {
            (
                0,
                -i64::from(2 * self.wins + self.draws),
                i64::from(self.lost) - won,
                -won,
            )
        } else {
            (self.rank, 0, 0, 0)
        }
    }
}

impl Bracket {
    /// Entries are seeded in list order. Invalid field sizes yield an empty draw.
    pub(crate) fn new(n: usize, knockout: bool) -> Self {
        let mut draw = Self::default();
        if !(3..=8).contains(&n) {
            return draw;
        }
        draw.rows = (0..n)
            .map(|player| Standing {
                player,
                ..Standing::default()
            })
            .collect();
        if knockout {
            // Missing seeds give the strongest seeds byes. Schedule the first
            // round before removing empty slots so a bye never becomes a win.
            let seeds: &[usize] = if n <= 4 {
                &[0, 3, 1, 2]
            } else {
                &[0, 7, 3, 4, 1, 6, 2, 5]
            };
            for pair in seeds.chunks_exact(2) {
                if pair[1] < n {
                    draw.pending.push_back([pair[0], pair[1]]);
                }
            }
            draw.survivors = Some(seeds.iter().copied().filter(|&p| p < n).collect());
        } else {
            // Rotate around one fixed entrant (a bye for odd fields). Every
            // rotating player occupies each signed offset once. Alternating
            // the fixed entrant's side keeps the final imbalance at most one.
            let ring = if n.is_multiple_of(2) { n - 1 } else { n };
            for r in 0..ring {
                if ring < n {
                    let pivot = if r % 2 == 0 { [ring, r] } else { [r, ring] };
                    draw.pending.push_back(pivot);
                }
                for offset in 1..=ring / 2 {
                    let a = (r + offset) % ring;
                    let b = (r + ring - offset) % ring;
                    let pair = if offset % 2 == 0 { [a, b] } else { [b, a] };
                    draw.pending.push_back(pair);
                }
            }
        }
        draw
    }

    pub(crate) fn next(&self) -> Option<[usize; 2]> {
        self.pending.front().copied()
    }

    /// Scores count rounds won by the left and right players. Validate both
    /// updated rows before consuming the match, including when loading a save.
    pub(crate) fn record(&mut self, score: [u32; 2]) -> Result<(), String> {
        if score[0] == score[1] {
            return Err("A match needs a winner".into());
        }
        self.record_score(score)
    }

    /// Timed matches can end level. Count a draw for both entrants and use
    /// their original seed only for advancement through an elimination draw.
    pub(crate) fn record_score(&mut self, [x, y]: [u32; 2]) -> Result<(), String> {
        let [a, b] = self.next().ok_or("No pending match")?;
        let left = self.rows[a].scored(x, y)?;
        let right = self.rows[b].scored(y, x)?;
        self.rows[a] = left;
        self.rows[b] = right;
        self.pending.pop_front();
        self.played += 1;
        if let Some(alive) = &mut self.survivors {
            let loser = if x < y || (x == y && a > b) { a } else { b };
            alive.retain(|&p| p != loser);
            // Each pending match in this round will eliminate one more player.
            self.rows[loser].rank = alive.len() - self.pending.len() + 1;
            if self.pending.is_empty() {
                for pair in alive.chunks_exact(2) {
                    self.pending.push_back([pair[0], pair[1]]);
                }
            }
        }
        Ok(())
    }

    /// Sort by points (two per win, one per draw), difference, then score.
    /// Ties use competition ranks (1, 1, 3) and preserve the entry list order.
    pub(crate) fn standings(&self) -> Vec<Standing> {
        let mut table = self.rows.clone();
        table.sort_by_key(Standing::order);
        let mut previous = None;
        let mut rank = 0;
        for (i, row) in table.iter_mut().enumerate() {
            let key = row.order();
            if previous != Some(key) {
                rank = i + 1;
                previous = Some(key);
            }
            row.rank = rank;
        }
        table
    }

    pub(crate) fn total(&self) -> usize {
        if self.survivors.is_some() {
            self.rows.len() - 1
        } else {
            self.played + self.pending.len()
        }
    }

    pub(crate) fn played(&self) -> usize {
        self.played
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn league_covers_each_pair_once_in_balanced_rounds() {
        for n in 3..=8 {
            let mut draw = Bracket::new(n, false);
            let mut seen = BTreeSet::new();
            let mut sides = vec![0_i32; n];
            let mut busy = BTreeSet::new();
            let count = n * (n - 1) / 2;
            while let Some([a, b]) = draw.next() {
                assert!(a < n && b < n && a != b);
                assert!(busy.insert(a) && busy.insert(b));
                assert!(seen.insert((a.min(b), a.max(b))));
                sides[a] += 1;
                sides[b] -= 1;
                // Lower seed number wins every series, from either side.
                draw.record(if a < b { [3, 1] } else { [1, 3] }).unwrap();
                assert_eq!(draw.played(), seen.len());
                assert_eq!(draw.total(), count);
                if draw.played().is_multiple_of(n / 2) {
                    busy.clear();
                }
            }
            assert_eq!(seen.len(), count);
            assert!(sides.iter().all(|s| s.abs() <= 1));
            for (p, row) in draw.standings().iter().enumerate() {
                let wins = (n - 1 - p) as u32;
                let losses = p as u32;
                assert_eq!((row.player, row.rank), (p, p + 1));
                assert_eq!((row.wins, row.losses), (wins, losses));
                assert_eq!(row.won, 3 * wins + losses);
                assert_eq!(row.lost, wins + 3 * losses);
            }
        }
    }

    #[test]
    fn every_knockout_path_respects_byes_rounds_and_places() {
        for n in 3_usize..=8 {
            for results in 0..(1_usize << (n - 1)) {
                let mut draw = Bracket::new(n, true);
                let mut live: BTreeSet<_> = (0..n).collect();
                let mut places = vec![1; n];
                let mut wins = vec![0; n];
                while live.len() > 1 {
                    let advance = live.len().next_power_of_two() / 2;
                    let byes = advance * 2 - live.len();
                    let mut round = live.clone();
                    for _ in 0..live.len() - advance {
                        let pair = draw.next().unwrap();
                        assert!(round.remove(&pair[0]) && round.remove(&pair[1]));
                        let side = (results >> draw.played()) & 1;
                        let loser = pair[1 - side];
                        wins[pair[side]] += 1;
                        places[loser] = advance + 1;
                        assert!(live.remove(&loser));
                        draw.record(if side == 0 { [2, 0] } else { [1, 2] })
                            .unwrap();
                        assert_eq!(draw.total(), n - 1);
                        assert_eq!(draw.played(), n - live.len());
                    }
                    assert!(round.into_iter().eq(0..byes));
                }
                assert_eq!(draw.next(), None);
                let table = draw.standings();
                assert_eq!(table.len(), n);
                assert!(live.contains(&table[0].player));
                assert!(table.windows(2).all(|w| w[0].rank <= w[1].rank));
                for row in table {
                    assert_eq!(row.rank, places[row.player]);
                    assert_eq!(row.wins, wins[row.player]);
                    assert_eq!(row.losses, u32::from(!live.contains(&row.player)));
                }
            }
        }
    }

    #[test]
    fn tied_league_uses_round_difference_then_rounds_won_then_shared_places() {
        let cycle = |scores: [[u32; 2]; 3]| {
            let mut draw = Bracket::new(3, false);
            while let Some([a, b]) = draw.next() {
                let winner = if (a + 1) % 3 == b { a } else { b };
                let [x, y] = scores[winner];
                draw.record(if winner == a { [x, y] } else { [y, x] })
                    .unwrap();
            }
            draw.standings()
                .into_iter()
                .map(|row| (row.player, row.rank))
                .collect::<Vec<_>>()
        };
        assert_eq!(cycle([[2, 1]; 3]), [(0, 1), (1, 1), (2, 1)]);
        assert_eq!(cycle([[3, 0], [3, 2], [3, 1]]), [(2, 1), (0, 2), (1, 3)]);
        assert_eq!(cycle([[3, 0], [2, 1], [2, 0]]), [(0, 1), (2, 1), (1, 3)]);
    }

    #[test]
    fn replaying_scores_restores_each_intermediate_draw() {
        for n in 3..=8 {
            for knockout in [false, true] {
                let mut draw = Bracket::new(n, knockout);
                let mut scores = Vec::new();
                while let Some([left, right]) = draw.next() {
                    let score = if left < right { [1, 2] } else { [2, 0] };
                    draw.record(score).unwrap();
                    scores.push(score);
                    let mut restored = Bracket::new(n, knockout);
                    for &saved in &scores {
                        restored.record(saved).unwrap();
                    }
                    assert_eq!(restored.next(), draw.next());
                    assert_eq!(restored.played(), draw.played());
                    assert_eq!(restored.standings(), draw.standings());
                }
            }
        }
    }

    #[test]
    fn invalid_sizes_scores_and_extra_results_leave_state_intact() {
        for knockout in [false, true] {
            for n in [0, 1, 2, 9, usize::MAX] {
                let mut draw = Bracket::new(n, knockout);
                assert_eq!((draw.played(), draw.total(), draw.next()), (0, 0, None));
                assert!(draw.standings().is_empty());
                assert!(draw.record([1, 0]).is_err());
            }
            let mut draw = Bracket::new(3, knockout);
            let start = draw.clone();
            for score in [[0, 0], [2, 2], [u32::MAX; 2]] {
                assert!(draw.record(score).is_err());
                assert_eq!(draw.next(), start.next());
                assert_eq!(draw.standings(), start.standings());
                assert_eq!(draw.played(), 0);
            }
            draw.record([u32::MAX, 0]).unwrap();
            let before = draw.clone();
            assert!(draw.record([1, 2]).is_err());
            assert_eq!(draw.next(), before.next());
            assert_eq!(draw.standings(), before.standings());
            assert_eq!(draw.played(), 1);
        }
        let mut draw = Bracket::new(3, true);
        draw.record([1, 0]).unwrap();
        draw.record([0, 1]).unwrap();
        let final_table = draw.standings();
        assert!(draw.record([1, 0]).is_err());
        assert_eq!(draw.standings(), final_table);
        assert_eq!(draw.played(), 2);
    }
}
