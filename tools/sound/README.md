# Sound for the jungle

All notes, drums, impacts and noise are synthesized here in Rust. No samples
or device access are needed. Build the game example `bomber-sound` and run
it from the game root with the corresponding configuration and assets.

- `bomber-sound render` rewrites the generated sounds in `assets/sound/`.
- `bomber-sound mix REPLAY.json OUTPUT.wav [seconds]` prints the stereo mix
  at 60 frames per second and reports prominent cues, frame, time and pan.
  The default runs through the result. The optional duration matches an
  excerpt of `bomber-frames replay --at 0 --rate 60` from the same directory.
- `bomber-sound monitor OUTPUT.wav` prints two excerpts. The menu loop wraps
  at 2 s and the battle starts at 5 s. A cut at 6 s takes it to the end of
  the battle loop, with the urgent layer at 8 s, a wrap at 10 s and a
  ten-bomb chain moving left to right at 12 s.

Files use little-endian 16-bit PCM at 24 kHz. Short sounds are mono, the
three music stems are stereo. Name them in the theme without the extension.
The melody and harmony in `music.rs` are arranged independently of the drums.
The 80 BPM menu has 24 bars. The 120 BPM battle has 32. Each instrument's
decay wraps into the next cycle, including the room reflections. The urgent
part shares the battle sample index, even when its gain is zero.

`game/src/sound.rs` chooses sounds from the same events and snapshot as the
renderer. It remembers the power and chain flag of a disappearing bomb,
uses the board's own model selection for the material of a box, and reads
travel and fuse pulses from the characters and bombs. The stereo bus in
`game/src/sound/mix.rs` applies level and speed variation, crossfades,
equal-power panning, music ducking, a voice limit and a soft peak ceiling.
