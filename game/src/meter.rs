//! Optional real-window frame interval log. No capture or user names.
use bevy::{prelude::*, window::PrimaryWindow};
use bomber_game::session::Session;
use std::{io::Write, time::Instant};

#[derive(Resource)]
pub struct Meter {
    enabled: bool,
    since: Option<Instant>,
    times: Vec<f64>,
}
impl Meter {
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            since: None,
            times: Vec::new(),
        }
    }
    fn save(&mut self, window: &Window, s: &Session) -> std::io::Result<()> {
        if self.times.is_empty() {
            return Ok(());
        }
        std::fs::create_dir_all("logs")?;
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open("logs/frame-times.tsv")?;
        if file.metadata()?.len() == 0 {
            writeln!(file, "size\tquality\tsamples\tmean_ms\tp99_ms")?;
        }
        let n = self.times.len();
        let (mean, p99) = summary(&mut self.times);
        self.times.clear();
        writeln!(
            file,
            "{}x{}\t{:?}\t{}\t{:0.3}\t{:0.3}",
            window.physical_width(),
            window.physical_height(),
            s.settings.quality,
            n,
            mean,
            p99
        )
    }
}
fn summary(times: &mut [f64]) -> (f64, f64) {
    times.sort_unstable_by(f64::total_cmp);
    let n = times.len();
    (
        times.iter().sum::<f64>() / n as f64,
        times[(n * 99).div_ceil(100) - 1],
    )
}
pub fn record(
    keys: Res<ButtonInput<KeyCode>>,
    mut meter: ResMut<Meter>,
    window: Single<&Window, With<PrimaryWindow>>,
    s: Res<Session>,
) {
    let toggle = s.binding.is_none() && keys.just_pressed(KeyCode::F4);
    if toggle {
        meter.enabled = !meter.enabled
    }
    if !meter.enabled && !toggle {
        return;
    }
    if toggle || !window.focused {
        meter.since = None;
    }
    if window.focused && meter.enabled {
        let now = Instant::now();
        if let Some(old) = meter.since.replace(now) {
            meter.times.push((now - old).as_secs_f64() * 1000.)
        }
    }
    if (meter.times.len() >= 300 || toggle || s.quit)
        && let Err(e) = meter.save(*window, &s)
    {
        meter.enabled = false;
        bomber_protocol::report(&format!("Frame log: {e}"));
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn uses_the_same_nearest_rank_as_the_film() {
        let mut times: Vec<_> = (1..=300).rev().map(f64::from).collect();
        assert_eq!(super::summary(&mut times), (150.5, 297.));
    }
}
