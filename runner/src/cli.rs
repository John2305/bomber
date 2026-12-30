use std::collections::BTreeMap;

pub const HELP: &str = "\
Usage: bomber-runner [OPTIONS]
       bomber-runner --verify FILE

  --left NAME --right NAME    Bots in seat order (default: Basic for both)
  --map ID [--wide]           Select a map and optionally its second layout
  --duel [--minutes 2|3|5]   Play Deathmatch for a fixed time without shrinking
  --eggs on|off               Override the egg schedule switch
  --rounds N                  Play N rounds, overriding --matches
  --matches N                 Play N matches (default: 1)
  --layout-rounds N           Keep each mosaic layout for N rounds (needs --rounds)
  --seed N --jobs N           Starting seed and number of workers (default: 1 each)
  --strict                    Use the live response deadline
  --out DIR                   Save replays and summary.json here (default: replays)
  --verify FILE               Check a replay with its original filename
  -h, --help                  Show this message without starting a match

Example: bomber-runner --left Basic --right Basic --map jungle --rounds 2
A match plays rounds until a side reaches the configured win target or crash limit.
Find bot names in bots/*/bot.toml and map IDs in config/maps/*.toml.
Try --map rooftops --wide for the wide layout. Seat 0 is left and seat 1 is right.
Only conflicting names move into repeat-2, repeat-3, ... under the output folder.
Use a fresh --out to keep all rounds from a run together.
summary.json always describes the latest completed run.
--jobs is capped at the available CPU count. Matches alternate starting corners.
--rounds rotates by round number across all workers.";

pub type Args<'a> = BTreeMap<&'a str, &'a str>;

/// Check every token before reading configuration, starting bots or opening files.
pub fn parse(args: &[String]) -> Result<Args<'_>, String> {
    let mut parsed = Args::new();
    let mut tokens = args.iter().map(String::as_str).peekable();
    while let Some(raw) = tokens.next() {
        let key = if raw == "-h" { "--help" } else { raw };
        if parsed.contains_key(key) {
            return Err(format!("duplicate argument {key}"));
        }
        let value = match key {
            "--help" | "--strict" | "--wide" | "--duel" => {
                if let Some(value) = tokens.peek()
                    && !value.starts_with('-')
                {
                    return Err(format!(
                        "{key} takes no value, got {value:?}. Omit {key} to disable it."
                    ));
                }
                ""
            }
            "--map" | "--eggs" | "--minutes" | "--rounds" | "--matches" | "--seed" | "--jobs"
            | "--left" | "--right" | "--out" | "--verify" | "--layout-rounds" => tokens
                .next()
                .filter(|v| {
                    !v.trim().is_empty()
                        && (!v.starts_with('-')
                            || (key == "--verify" && !v.starts_with("--") && *v != "-h"))
                })
                .ok_or_else(|| format!("missing value for {key}"))?,
            _ => return Err(format!("unknown argument {key:?}")),
        };
        parsed.insert(key, value);
    }
    if parsed.contains_key("--verify") && parsed.len() != 1 {
        return Err("use --verify FILE without match options".into());
    }
    if parsed.contains_key("--wide") && !parsed.contains_key("--map") {
        return Err("--wide requires --map ID".into());
    }
    if parsed.contains_key("--layout-rounds")
        && (parsed.get("--map").copied() != Some("mosaic") || !parsed.contains_key("--rounds"))
    {
        return Err("--layout-rounds requires --map mosaic and --rounds".into());
    }
    for key in ["--rounds", "--matches", "--jobs", "--layout-rounds"] {
        if let Some(value) = parsed.get(key)
            && !matches!(value.parse::<u32>(), Ok(n) if n > 0)
        {
            return Err(format!("{key} expects a positive integer, got {value:?}"));
        }
    }
    if let Some(seed) = parsed.get("--seed")
        && seed.parse::<u64>().is_err()
    {
        return Err(format!("--seed expects an unsigned integer, got {seed:?}"));
    }
    if let Some(&value) = parsed.get("--eggs")
        && !matches!(value, "on" | "off")
    {
        return Err(format!("--eggs expects on or off, got {value:?}"));
    }
    if let Some(&minutes) = parsed.get("--minutes")
        && (!parsed.contains_key("--duel") || !matches!(minutes, "2" | "3" | "5"))
    {
        return Err("--minutes requires --duel and 2, 3 or 5".into());
    }
    Ok(parsed)
}

/// Use the same stride and worker count when the host has fewer CPUs than requested.
pub fn workers(requested: usize, rounds: usize) -> usize {
    let active = requested.min(rounds);
    let capacity = std::thread::available_parallelism().map_or(1, usize::from);
    if active > capacity {
        eprintln!("--jobs {requested}: using {capacity} workers (available CPU count)");
    }
    active.min(capacity)
}

#[test]
fn worker_count_never_exceeds_work_or_available_cpus() {
    assert_eq!(workers(usize::MAX, 1), 1);
    let capacity = std::thread::available_parallelism().map_or(1, usize::from);
    assert_eq!(workers(usize::MAX, usize::MAX), capacity);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(text: &str) -> Result<(), String> {
        let args: Vec<_> = text.split_whitespace().map(str::to_owned).collect();
        parse(&args).map(|_| ())
    }

    #[test]
    fn rejects_stray_flags_values_and_duplicates() {
        for (text, needle) in [
            ("--mapp steps", "--mapp"),
            ("--seed", "--seed"),
            ("--jobs --help", "--jobs"),
            ("--seed 7 8", "8"),
            ("--seed 1 --seed 2", "duplicate"),
            ("--help --typo", "--typo"),
            ("--verify some.json --help", "--verify"),
            ("--verify -h", "--verify"),
            ("--eggs mistake --help", "--eggs"),
            ("-x", "-x"),
            ("--rounds 0", "--rounds"),
            ("--jobs nope", "--jobs"),
            ("--matches 4294967296", "--matches"),
            ("--seed nope", "--seed"),
            ("--duel --minutes 1", "--minutes"),
            ("--minutes 3", "--duel"),
            ("--wide", "--map"),
            ("--layout-rounds 1", "--map mosaic"),
            ("--map mosaic --layout-rounds 1", "--rounds"),
            (
                "--map mosaic --rounds 2 --layout-rounds 0",
                "--layout-rounds",
            ),
            ("--verify a --strict", "--verify"),
            ("--eggs no", "--eggs"),
            ("--strict --strict", "duplicate"),
            ("--strict off", "Omit --strict"),
            ("--wide on", "Omit --wide"),
        ] {
            let error = check(text).unwrap_err();
            assert!(error.contains(needle), "{text}: {error}");
        }
        assert!(parse(&["--seed".into(), "  ".into()]).is_err());
    }

    #[test]
    fn accepts_documented_forms() {
        for text in [
            "",
            "-h",
            "--help",
            "--left Scout --right Basic --rounds 2 --matches 1 --seed 0 --out results",
            "--map rooftops --wide --eggs on --jobs 2 --strict",
            "--duel --minutes 5",
            "--verify original.json",
            "--map mosaic --rounds 4 --layout-rounds 2",
            "--verify -round.json",
        ] {
            check(text).unwrap();
        }
        assert!(parse(&["-h".into()]).unwrap().contains_key("--help"));
        assert!(parse(&["--verify".into(), "replay folder/round 1.json".into()]).is_ok());
    }
}
