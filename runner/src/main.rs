mod cli;

use bomber_core::{EventKind, Rules, World};
use bomber_protocol::{
    Bot, discover,
    host::{Match, Mode},
    replay::Replay,
};
use std::{
    collections::BTreeMap,
    io,
    path::{Path, PathBuf},
    thread,
    time::Instant,
};

struct Options {
    sides: Vec<Option<Bot>>,
    seed: u64,
    rounds: Option<u32>,
    layout_rounds: Option<u32>,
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
    knocked_out: Vec<u32>,
    match_wins: Vec<u32>,
    match_draws: u32,
    overtime: u32,
    contact_rounds: BTreeMap<&'static str, u32>,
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
            (&mut self.knocked_out, other.knocked_out),
            (&mut self.match_wins, other.match_wins),
        ] {
            out.resize(src.len(), 0);
            for (a, b) in out.iter_mut().zip(src) {
                *a += b
            }
        }
        for (name, n) in other.contact_rounds {
            *self.contact_rounds.entry(name).or_default() += n;
        }
        self.match_draws += other.match_draws;
        self.overtime += other.overtime;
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
    if w.result.is_none() {
        return Err(io::Error::other(format!(
            "incomplete replay after {} ticks",
            w.tick
        )));
    }
    if w.tick as usize != replay.actions.len() {
        return Err(io::Error::other(format!(
            "extra replay actions after the result at tick {}",
            w.tick
        )));
    }
    Ok(w)
}

// Preserve the original six fields in every filename. They carry playback settings.
fn save_round(
    root: &Path,
    replay: &Replay,
    r: &Rules,
    rotation: usize,
    round: u32,
) -> io::Result<PathBuf> {
    let mut folder = root.to_path_buf();
    let mut number = 1u64;
    loop {
        match replay.save(&folder, r, rotation, round) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists && folder.is_dir() => {
                number += 1;
                folder = root.join(format!("repeat-{number}"));
            }
            result => return result,
        }
    }
}

// A worker can run any subset of matches. Starting corners belong to the
// match and its local round, independent of how many workers were started.
fn starting_corner(index: u32, local: u32, fixed_rounds: bool, seats: usize) -> usize {
    let round = if fixed_rounds { 0 } else { local };
    ((u64::from(index) + u64::from(round)) % seats as u64) as usize
}

#[test]
fn changing_workers_does_not_change_the_starting_corner() {
    for workers in [1u32, 2, 3] {
        let mut pairs = vec![[0; 2]; 4];
        for worker in 0..workers {
            for index in (worker..4).step_by(workers as usize) {
                for local in 0..2u32 {
                    pairs[index as usize][local as usize] = starting_corner(index, local, false, 2);
                    assert_eq!(starting_corner(index, local, true, 2), index as usize % 2);
                }
            }
        }
        assert_eq!(pairs, [[0, 1], [1, 0], [0, 1], [1, 0]]);
    }
}

fn worker(o: &Options, r: &Rules, job: u32) -> io::Result<Totals> {
    let seats = o.sides.len();
    let mut stats = Totals {
        wins: vec![0; seats],
        corners: vec![0; seats],
        self_kills: vec![0; seats],
        knocked_out: vec![0; seats],
        match_wins: vec![0; seats],
        ..Default::default()
    };
    let mut index = job;
    while index < o.rounds.unwrap_or(o.matches) {
        let mut host = Match::new(
            o.sides.clone(),
            o.mode,
            PathBuf::from(format!("logs/job-{job}")),
        );
        let mut local = 0u32;
        loop {
            let serial = if o.rounds.is_some() { index } else { local };
            let seed = if o.rounds.is_some() {
                o.seed.wrapping_add(index as u64)
            } else {
                o.seed
                    .wrapping_add((index as u64) << 32)
                    .wrapping_add(u64::from(local))
            };
            let rotation = starting_corner(index, local, o.rounds.is_some(), seats);
            let layout_seed = o
                .layout_rounds
                .map_or(seed, |n| o.seed.wrapping_add(u64::from(index / n)));
            let mut board = r.clone();
            board.prepare_round(layout_seed).map_err(io::Error::other)?;
            let r = &board;
            let mut w = World::new(r.clone(), seed, rotation);
            let mut replay = Replay::new(seed, r);
            host.begin(r);
            while w.result.is_none() {
                replay.actions.push(host.step(&mut w, &[]));
                for e in &w.events {
                    if e.kind == EventKind::Death
                        && let Some(seat) = e.seat
                    {
                        if w.players[seat].self_kill {
                            stats.self_kills[seat] += 1;
                        } else {
                            stats.knocked_out[seat] += 1;
                        }
                    }
                    stats.kicks += u32::from(e.kind == EventKind::Kick);
                    stats.throws += u32::from(e.kind == EventKind::Throw);
                }
            }
            let done = host.end_round(&w);
            let round = serial
                .checked_add(1)
                .ok_or_else(|| io::Error::other("too many rounds in a match"))?;
            let path = save_round(&o.root, &replay, r, rotation, round).map_err(|e| {
                io::Error::new(
                    e.kind(),
                    format!("cannot save replay in {}: {e}", o.root.display()),
                )
            })?;
            let mut settings = r.clone();
            let (recorded, side) = Replay::read(&path, &mut settings)
                .map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", path.display())))?;
            let start = Instant::now();
            let repeat = recorded.run(&settings, side);
            stats.core_ns += start.elapsed().as_nanos();
            if repeat.tick != w.tick
                || repeat.result != w.result
                || repeat.events != w.events
                || repeat.contacts != w.contacts
                || repeat.features != w.features
                || repeat.duel != w.duel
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
            let c = w.contacts;
            for (name, active) in [
                ("prism", c.prism),
                ("spray", c.spray),
                ("groove", c.groove),
                ("line", c.line),
                ("wind", c.wind),
                ("wind_over_line", c.wind_over_line),
                ("wind_into_prism", c.wind_into_prism),
            ] {
                *stats.contact_rounds.entry(name).or_default() += u32::from(active);
            }
            stats.overtime += u32::from(w.duel.is_some_and(|d| d.overtime));
            stats.verified += 1;
            stats.rounds += 1;
            stats.ticks += w.tick as u64;
            if let Some(i) = w.result.unwrap().winner {
                stats.wins[i] += 1;
                stats.corners[(i + rotation) % seats] += 1;
            } else {
                stats.draws += 1
            }
            local += 1;
            if let Some(limit) = o.rounds {
                index = index.saturating_add(o.jobs);
                if index >= limit {
                    break;
                }
            }
            if done {
                break;
            }
        }
        // A fixed round budget can truncate the last match on each worker.
        if o.rounds.is_none() {
            if let Some(winner) = host.winner(r) {
                stats.match_wins[winner] += 1;
            } else {
                stats.match_draws += 1;
            }
        }
        host.close(r);
        for seat in &host.seats {
            stats.late += seat.stats.late;
            stats.invalid += seat.stats.invalid;
            stats.crashes += seat.stats.crashes;
        }
        if o.rounds.is_none() {
            index = index.saturating_add(o.jobs)
        }
    }
    Ok(stats)
}
fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("bomber-runner: {e}\nTry 'bomber-runner --help' for usage.");
            std::process::ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let parsed = cli::parse(&args)?;
    if parsed.contains_key("--help") {
        println!("{}", cli::HELP);
        return Ok(());
    }
    let arg = |key: &str| parsed.get(key).copied();
    let mut r = Rules::load().map_err(|e| format!("config/rules.toml: {e}"))?;
    if let Some(flag) = arg("--eggs") {
        r.eggs = flag == "on";
        r.validate()?;
    }
    if let Some(id) = arg("--map") {
        let wide = parsed.contains_key("--wide");
        r.select_map(id, wide)?;
        if wide && !r.wide() {
            return Err(format!("--map {id} has no --wide layout").into());
        }
    }
    if let Some(file) = arg("--verify") {
        let w = verify(Path::new(file), &r).map_err(|e| format!("{file}: {e}"))?;
        println!("tick={} result={:?}", w.tick, w.result.unwrap());
        return Ok(());
    }
    if parsed.contains_key("--duel") {
        r.duel = true;
        r.minutes = arg("--minutes").unwrap_or("3").parse()?;
        r.apply_duel_settings();
        r.validate()?;
    }
    check_start(&r)?;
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
    let mut options = Options {
        sides,
        seed: arg("--seed").unwrap_or("1").parse()?,
        rounds: arg("--rounds").map(str::parse).transpose()?,
        layout_rounds: arg("--layout-rounds").map(str::parse).transpose()?,
        matches: arg("--matches").unwrap_or("1").parse()?,
        jobs: arg("--jobs").unwrap_or("1").parse()?,
        mode: if parsed.contains_key("--strict") {
            Mode::Strict
        } else {
            Mode::Offline
        },
        root: arg("--out").unwrap_or("replays").into(),
    };
    options.jobs = cli::workers(
        options.jobs as usize,
        options.rounds.unwrap_or(options.matches) as usize,
    ) as u32;
    let mut all = Totals::default();
    let results = thread::scope(|scope| {
        let mut jobs = vec![];
        for i in 0..options.jobs {
            let o = &options;
            let rules = &r;
            jobs.push(
                thread::Builder::new()
                    .spawn_scoped(scope, move || worker(o, rules, i))
                    .map_err(|e| {
                        io::Error::new(e.kind(), format!("cannot start worker {i} for --jobs: {e}"))
                    })?,
            );
        }
        jobs.into_iter()
            .map(|j| j.join().map_err(|_| io::Error::other("worker stopped"))?)
            .collect::<io::Result<Vec<_>>>()
    })?;
    for result in results {
        all.add(result)
    }
    let summary = serde_json::json!({"rounds":all.rounds,"wins":all.wins,"corner_wins":all.corners,"draws":all.draws,
        "knocked_out":all.knocked_out, "overtime":all.overtime,"contact_rounds":all.contact_rounds,
        "match_wins":all.match_wins,"match_draws":all.match_draws,
        "self_kills":all.self_kills,"kicks":all.kicks,"throws":all.throws,"mean_seconds":all.ticks as f64/r.tick_rate as f64/all.rounds.max(1) as f64,
        "ticks":all.ticks,"late":all.late,"invalid":all.invalid,"crashes":all.crashes,"verified":all.verified,
        "core_ticks_per_second":all.ticks as u128*1_000_000_000/all.core_ns.max(1)});
    println!("{summary}");
    let file = options.root.join("summary.json");
    std::fs::write(&file, serde_json::to_string_pretty(&summary)?)
        .map_err(|e| format!("cannot save {}: {e}", file.display()))?;
    Ok(())
}

fn check_start(r: &Rules) -> Result<(), &'static str> {
    if r.shrink
        && r.minutes > 0
        && r.rings
            .first()
            .is_some_and(|&s| u64::from(s) >= u64::from(r.minutes) * 60)
    {
        return Err(
            "config/rules.toml: the first ring closes at the start. Increase minutes or disable shrink.",
        );
    }
    Ok(())
}

#[test]
fn a_match_cannot_start_with_thorns_on_both_spawns() {
    let mut r = Rules {
        minutes: 1,
        shrink: true,
        ..Default::default()
    };
    assert!(check_start(&r).is_err());
    r.minutes = 2;
    assert!(check_start(&r).is_ok());
    r.minutes = 0;
    assert!(check_start(&r).is_ok());
    r.minutes = 1;
    r.rings.clear();
    assert!(check_start(&r).is_ok());
}

#[test]
fn repeated_rounds_leave_previous_tapes_intact() {
    let root = PathBuf::from(format!("logs/repeat-{}", std::process::id()));
    std::fs::create_dir_all("logs").unwrap();
    std::fs::create_dir(&root).unwrap();
    let mut r = Rules::default();
    let mut tape = Replay::new(17, &r);
    tape.actions.push(vec![bomber_core::Action::default(); 2]);
    let original = save_round(&root, &tape, &r, 1, 2).unwrap();
    let bytes = std::fs::read(&original).unwrap();
    tape.actions[0][1].bomb = true;
    for n in 2..=3 {
        let next = save_round(&root, &tape, &r, 1, 2).unwrap();
        assert_eq!(next.file_name(), original.file_name());
        assert_eq!(next.parent().unwrap(), root.join(format!("repeat-{n}")));
        let (round, side) = Replay::read(&next, &mut r).unwrap();
        assert_eq!(side, 1);
        assert!(round.actions[0][1].bomb);
    }
    assert_eq!(std::fs::read(&original).unwrap(), bytes);
    std::fs::remove_dir_all(root).unwrap();
}
