use bomber_core::{EventKind, Rules, World};
use bomber_protocol::{
    Bot, discover,
    host::{Match, Mode},
    replay::Replay,
};
use std::{
    io,
    path::{Path, PathBuf},
    thread,
    time::Instant,
};

struct Options {
    sides: Vec<Option<Bot>>,
    seed: u64,
    rounds: Option<u32>,
    matches: u32,
    jobs: u32,
    mode: Mode,
    root: PathBuf,
}
#[derive(Default)]
struct Totals {
    rounds: u32,
    wins: Vec<u32>,
    corners: Vec<u32>,
    draws: u32,
    self_kills: Vec<u32>,
    ticks: u64,
    late: u32,
    invalid: u32,
    crashes: u32,
    verified: u32,
    kicks: u32,
    throws: u32,
    core_ns: u128,
}
impl Totals {
    fn add(&mut self, other: Self) {
        for (out, src) in [
            (&mut self.wins, other.wins),
            (&mut self.corners, other.corners),
            (&mut self.self_kills, other.self_kills),
        ] {
            out.resize(src.len(), 0);
            for (a, b) in out.iter_mut().zip(src) {
                *a += b
            }
        }
        self.rounds += other.rounds;
        self.draws += other.draws;
        self.ticks += other.ticks;
        self.late += other.late;
        self.invalid += other.invalid;
        self.crashes += other.crashes;
        self.verified += other.verified;
        self.kicks += other.kicks;
        self.throws += other.throws;
        self.core_ns += other.core_ns;
    }
}
fn verify(path: &Path, r: &Rules) -> io::Result<World> {
    let mut rules = r.clone();
    let (replay, rotation) = Replay::read(path, &mut rules)?;
    let w = replay.run(&rules, rotation);
    if w.result.is_none() || w.tick as usize != replay.actions.len() {
        return Err(io::Error::other("Incomplete replay"));
    }
    Ok(w)
}

fn worker(o: &Options, r: &Rules, job: u32) -> io::Result<Totals> {
    let seats = o.sides.len();
    let mut stats = Totals {
        wins: vec![0; seats],
        corners: vec![0; seats],
        self_kills: vec![0; seats],
        ..Default::default()
    };
    let mut index = job;
    let mut series = 0;
    while index < o.rounds.unwrap_or(o.matches) {
        let mut host = Match::new(
            o.sides.clone(),
            o.mode,
            PathBuf::from(format!("logs/job-{job}")),
        );
        let mut local = 0;
        loop {
            let serial = if o.rounds.is_some() { index } else { series };
            let seed = if o.rounds.is_some() {
                o.seed.wrapping_add(index as u64)
            } else {
                o.seed
                    .wrapping_add((index as u64) << 32)
                    .wrapping_add(local)
            };
            let rotation = serial as usize % seats;
            let mut w = World::new(r.clone(), seed, rotation);
            let mut replay = Replay::new(seed, r);
            host.begin(r);
            while w.result.is_none() {
                replay.actions.push(host.step(&mut w, &[]));
                for e in &w.events {
                    stats.kicks += u32::from(e.kind == EventKind::Kick);
                    stats.throws += u32::from(e.kind == EventKind::Throw);
                }
            }
            let done = host.end_round(&w);
            let path = replay.save(&o.root, r, rotation, serial + 1)?;
            let mut settings = r.clone();
            let (recorded, side) = Replay::read(&path, &mut settings)?;
            let start = Instant::now();
            let repeat = recorded.run(&settings, side);
            stats.core_ns += start.elapsed().as_nanos();
            if repeat.tick != w.tick
                || repeat.result != w.result
                || repeat.events != w.events
                || repeat.features != w.features
                || repeat.eggs != w.eggs
                || repeat.items != w.items
                || repeat.players.iter().zip(&w.players).any(|(a, b)| {
                    a.pos != b.pos
                        || a.travel != b.travel
                        || (a.bombs, a.fire, a.speed) != (b.bombs, b.fire, b.speed)
                        || a.alive != b.alive
                        || a.self_kill != b.self_kill
                })
            {
                return Err(io::Error::other(format!(
                    "Replay mismatch: {}",
                    path.display()
                )));
            }
            stats.verified += 1;
            stats.rounds += 1;
            stats.ticks += w.tick as u64;
            if let Some(i) = w.result.unwrap().winner {
                stats.wins[i] += 1;
                stats.corners[(i + rotation) % seats] += 1;
            } else {
                stats.draws += 1
            }
            for p in &w.players {
                stats.self_kills[p.seat] += u32::from(p.self_kill)
            }
            series += 1;
            local += 1;
            if let Some(limit) = o.rounds {
                index += o.jobs;
                if index >= limit {
                    break;
                }
            }
            if done {
                break;
            }
        }
        host.close(r);
        for seat in &host.seats {
            stats.late += seat.stats.late;
            stats.invalid += seat.stats.invalid;
            stats.crashes += seat.stats.crashes;
        }
        if o.rounds.is_none() {
            index += o.jobs
        }
    }
    Ok(stats)
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    let arg = |key: &str| args.windows(2).find(|p| p[0] == key).map(|p| p[1].as_str());
    let mut r = Rules::load()?;
    if let Some(flag) = arg("--eggs") {
        r.eggs = match flag {
            "off" => false,
            "on" => true,
            _ => return Err("Expected --eggs on or off".into()),
        };
        r.validate()?;
    }
    if let Some(id) = arg("--map") {
        r.select_map(id, args.iter().any(|a| a == "--wide"))?;
    }
    if let Some(file) = arg("--verify") {
        let w = verify(Path::new(file), &r)?;
        println!("tick={} result={:?}", w.tick, w.result.unwrap());
        return Ok(());
    }
    let bots = discover();
    let mut sides = vec![];
    for key in ["--left", "--right"] {
        let name = arg(key).unwrap_or("Basic");
        sides.push(Some(
            bots.iter()
                .find(|b| b.name == name)
                .ok_or(format!("Unknown bot {name}"))?
                .clone(),
        ));
    }
    let options = Options {
        sides,
        seed: arg("--seed").unwrap_or("1").parse()?,
        rounds: arg("--rounds").map(str::parse).transpose()?,
        matches: arg("--matches").unwrap_or("1").parse()?,
        jobs: arg("--jobs").unwrap_or("1").parse::<u32>()?.max(1),
        mode: if args.iter().any(|a| a == "--strict") {
            Mode::Strict
        } else {
            Mode::Offline
        },
        root: arg("--out").unwrap_or("replays").into(),
    };
    let mut all = Totals::default();
    let results = thread::scope(|scope| {
        let mut jobs = vec![];
        for i in 0..options.jobs.min(options.rounds.unwrap_or(options.matches)) {
            let o = &options;
            let rules = &r;
            jobs.push(scope.spawn(move || worker(o, rules, i)));
        }
        jobs.into_iter()
            .map(|j| j.join().unwrap())
            .collect::<io::Result<Vec<_>>>()
    })?;
    for result in results {
        all.add(result)
    }
    let summary = serde_json::json!({"rounds":all.rounds,"wins":all.wins,"corner_wins":all.corners,"draws":all.draws,
        "self_kills":all.self_kills,"kicks":all.kicks,"throws":all.throws,"mean_seconds":all.ticks as f64/r.tick_rate as f64/all.rounds.max(1) as f64,
        "ticks":all.ticks,"late":all.late,"invalid":all.invalid,"crashes":all.crashes,"verified":all.verified,
        "core_ticks_per_second":all.ticks as u128*1_000_000_000/all.core_ns.max(1)});
    println!("{summary}");
    std::fs::create_dir_all(&options.root)?;
    std::fs::write(
        options.root.join("summary.json"),
        serde_json::to_string_pretty(&summary)?,
    )?;
    Ok(())
}
