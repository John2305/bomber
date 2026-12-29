//! A single continuous source. Neither the renderer nor gameplay waits for
//! the sound card. The film fixture drains the same source with its own clock.
use super::{
    Cue, Happening, Score, Session, Snapshot, Theme,
    mix::{Bank, Bed, Hit, Mixer, RATE},
    tracks,
};
use bevy::{
    audio::{AddAudioSource, AudioPlugin, Decodable, Source},
    prelude::*,
};
use std::{
    num::{NonZeroU16, NonZeroU32},
    path::Path,
    sync::{Arc, Mutex},
    time::Duration,
};

#[derive(Default)]
struct Packet {
    bed: Bed,
    cues: Vec<Hit>,
    keys: Option<[String; 3]>,
}
type Mail = Arc<Mutex<Packet>>;

#[derive(Resource)]
pub struct Conductor {
    score: Score,
    mail: Mail,
    keys: [String; 3],
}
impl Conductor {
    fn new(theme: &Theme, bank: Bank) -> (Self, Output) {
        let mail = Mail::default();
        let names = tracks(theme);
        let output = Output {
            bank,
            mail: mail.clone(),
            keys: names.map(str::to_owned),
        };
        (
            Self {
                score: Score::default(),
                mail,
                keys: names.map(str::to_owned),
            },
            output,
        )
    }
    fn send(&mut self, theme: &Theme, bed: Bed, mut hits: Vec<Hit>) {
        let mut packet = self.mail.lock().unwrap();
        packet.bed = bed;
        let names = tracks(theme);
        if names != self.keys {
            self.keys = names.map(str::to_owned);
            packet.keys = Some(self.keys.clone());
        }
        packet.cues.append(&mut hits);
        // Avoid accumulating stale events when an audio device is unavailable.
        let excess = packet.cues.len().saturating_sub(96);
        if excess > 0 {
            packet.cues.drain(..excess);
        }
    }
}
pub fn play(
    conductor: Option<ResMut<Conductor>>,
    s: Res<Session>,
    view: Res<Snapshot>,
    theme: Res<Theme>,
    mut events: MessageReader<Happening>,
    mut cues: MessageReader<Cue>,
) {
    let Some(mut conductor) = conductor else {
        return;
    };
    let (bed, hits) = conductor.score.frame(
        &s,
        &view,
        &theme,
        events
            .read()
            .filter(|e| e.round == view.round)
            .map(|e| &e.event),
        cues.read().copied(),
    );
    conductor.send(&theme, bed, hits);
}

pub struct Stream {
    bus: Mixer,
    mail: Mail,
    right: Option<f32>,
    until_poll: usize,
}
impl Iterator for Stream {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        if let Some(value) = self.right.take() {
            return Some(value);
        }
        if self.until_poll == 0 {
            // Try every millisecond. Never take a contended lock on this side.
            if let Ok(mut packet) = self.mail.try_lock() {
                let new = std::mem::take(&mut *packet);
                packet.bed = new.bed;
                drop(packet);
                if let Some(keys) = new.keys {
                    self.bus.switch(keys.each_ref().map(String::as_str))
                }
                self.bus.push(new.bed, new.cues);
            }
            self.until_poll = RATE / 1000;
        }
        self.until_poll -= 1;
        let [l, r] = self.bus.next_frame();
        self.right = Some(r);
        Some(l)
    }
}
impl Source for Stream {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> NonZeroU16 {
        NonZeroU16::new(2).unwrap()
    }
    fn sample_rate(&self) -> NonZeroU32 {
        NonZeroU32::new(RATE as u32).unwrap()
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}
#[derive(Asset, TypePath)]
struct Output {
    bank: Bank,
    mail: Mail,
    keys: [String; 3],
}
impl Decodable for Output {
    type Decoder = Stream;
    fn decoder(&self) -> Self::Decoder {
        Stream {
            bus: Mixer::new(self.bank.clone(), self.keys.each_ref().map(String::as_str)),
            mail: self.mail.clone(),
            right: None,
            until_poll: 0,
        }
    }
}
fn start(mut commands: Commands, mut audio: ResMut<Assets<Output>>, theme: Res<Theme>) {
    let Some(bank) = load() else { return };
    let (control, output) = Conductor::new(&theme, bank);
    let handle = audio.add(output);
    commands.insert_resource(control);
    commands.spawn((AudioPlayer(handle), PlaybackSettings::ONCE));
}
fn load() -> Option<Bank> {
    match Bank::load(&crate::voxel::assets().join("sound")) {
        Ok(bank) => Some(bank),
        Err(e) => {
            bomber_protocol::report(&format!("Sound unavailable: {e}"));
            None
        }
    }
}
pub(crate) fn register(app: &mut App) {
    if app.is_plugin_added::<AudioPlugin>() {
        app.add_audio_source::<Output>().add_systems(Startup, start);
    }
}

#[cfg(test)]
mod checks {
    use super::*;
    #[test]
    fn stream_receives_a_new_cue_within_one_frame_and_once() {
        let theme = Theme::load("jungle").unwrap();
        let mut latest = 0;
        let bank = load().unwrap();
        for phase in 0..RATE / 1000 {
            let (mut writer, source) = Conductor::new(&theme, bank.clone());
            let mut reader = source.decoder();
            assert_eq!(reader.sample_rate().get(), RATE as u32);
            assert_eq!(reader.channels().get(), 2);
            assert!(reader.by_ref().take(phase * 2).all(|x| x == 0.));
            writer.send(
                &theme,
                Bed {
                    effects: 0.4096,
                    ..default()
                },
                vec![Hit {
                    name: "place".into(),
                    pan: 1.,
                    gain: 1.,
                    rate: 1.,
                }],
            );
            let mut first = None;
            for i in 0..RATE {
                let (l, r) = (reader.next().unwrap(), reader.next().unwrap());
                assert_eq!(l, 0.);
                if r.abs() > 0.001 {
                    first.get_or_insert(i);
                    assert!(i < RATE / 2);
                }
            }
            latest = latest.max(first.unwrap());
        }
        println!("24 scheduler offsets: latest onset {latest} samples at {RATE} Hz");
        assert!(latest < RATE / 60);
    }
}

/// Kept separate from the desktop plugin. No speaker, sink or microphone.
#[derive(Resource)]
pub struct Print {
    stream: Stream,
    pcm: Vec<i16>,
    elapsed: f64,
    frames: usize,
}
impl Print {
    pub fn attach(app: &mut App) {
        assert!(!app.is_plugin_added::<AudioPlugin>());
        let theme = app.world().resource::<Theme>();
        let bank = load().expect("Audio bank");
        let (control, output) = Conductor::new(theme, bank);
        let stream = output.decoder();
        app.insert_resource(control);
        app.insert_resource(Self {
            stream,
            pcm: vec![],
            elapsed: 0.,
            frames: 0,
        });
    }
    pub fn advance(&mut self, seconds: f64, take: bool) {
        self.elapsed += seconds;
        let end = (self.elapsed * RATE as f64).round() as usize;
        for _ in self.frames..end {
            for _ in 0..2 {
                let v = self.stream.next().unwrap();
                if take {
                    self.pcm.push((v * 32767.).round() as i16)
                }
            }
        }
        self.frames = end;
    }
    pub fn write(&self, path: &Path) {
        let mut buf = Vec::new();
        let len = self.pcm.len() as u32 * 2;
        buf.extend(b"RIFF");
        buf.extend((len + 36).to_le_bytes());
        buf.extend(b"WAVEfmt ");
        buf.extend(16u32.to_le_bytes());
        buf.extend([1, 0, 2, 0]);
        buf.extend((RATE as u32).to_le_bytes());
        buf.extend((RATE as u32 * 4).to_le_bytes());
        buf.extend([4, 0, 16, 0]);
        buf.extend(b"data");
        buf.extend(len.to_le_bytes());
        for s in &self.pcm {
            buf.extend(s.to_le_bytes());
        }
        std::fs::write(path, buf).unwrap();
        println!(
            "Stereo {} samples, peak {:0.4}",
            len / 4,
            self.pcm.iter().map(|v| v.unsigned_abs()).max().unwrap_or(0) as f32 / 32767.
        );
    }
}
