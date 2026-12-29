//! Group detonations by the first spark. The simulation stays authoritative:
//! only a bomb it actually marked as triggered can join a group.
use super::{Arena, EventKind, Tally};
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct Chains {
    roots: BTreeMap<u64, u64>,
    runs: BTreeMap<u64, (usize, u32)>,
}

impl Chains {
    pub fn observe(&mut self, before: &Arena, now: &Arena, tallies: &mut [Tally]) {
        for e in &now.events {
            let (Some(id), Some(owner)) = (e.id, e.seat) else {
                continue;
            };
            match e.kind {
                // A charge dropped on an old flame can start moving this tick.
                EventKind::Place => {
                    if let Some(f) = before.flames.iter().find(|f| f.at == [e.x, e.y]) {
                        self.roots.insert(id, self.root(f.bomb));
                    }
                }
                EventKind::Explode => {
                    let root = self.root(id);
                    let (seat, total) = self.runs.entry(root).or_insert((owner, 0));
                    *total += 1;
                    // A lone charge is not a chain. Count branches only when
                    // they actually explode and credit the starting seat.
                    if *total >= 2
                        && let Some(t) = tallies.get_mut(*seat)
                    {
                        t.chain = t.chain.max(*total);
                    }
                    // The engine commits simultaneous blasts in event order.
                    // An overlapping arm must not transfer an existing chain.
                    let Some(arms) = e.arms else { continue };
                    for b in now.bombs.iter().filter(|b| b.triggered && b.grounded()) {
                        let [x, y] = now.at(b.pos);
                        let (dx, dy) = (x - e.x, y - e.y);
                        if (dx == 0 && (-arms[0]..=arms[2]).contains(&dy))
                            || (dy == 0 && (-arms[3]..=arms[1]).contains(&dx))
                        {
                            self.roots.entry(b.id).or_insert(root);
                        }
                    }
                }
                _ => (),
            }
        }
        // Keep ancestry while a live charge or residual flame refers to it.
        if !self.runs.is_empty() {
            if now.bombs.is_empty() && now.flames.is_empty() {
                self.roots.clear();
                self.runs.clear();
            } else if self.runs.len() > 64 {
                self.roots.retain(|&id, _| {
                    now.bombs.iter().any(|b| b.id == id) || now.flames.iter().any(|f| f.bomb == id)
                });
                self.runs.retain(|&id, _| {
                    self.roots.values().any(|&root| root == id)
                        || now.flames.iter().any(|f| f.bomb == id)
                });
            }
        }
    }
    fn root(&self, id: u64) -> u64 {
        self.roots.get(&id).copied().unwrap_or(id)
    }
}
