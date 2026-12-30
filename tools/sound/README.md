# Music and sound effects

All notes, drums, impacts and noise are synthesized here in Rust. No samples
or device access are needed. Build the game example `bomber-sound` and run
it from the game root with the corresponding configuration and assets.

- `bomber-sound render` rewrites the generated sounds in `assets/sound/`.
- `bomber-sound objectives` writes Treasure and Sweep. The two arrangements
  share the melody in `music.rs`. Plucked strings and struck wood lead the
  first, a reed and a wooden shell trade phrases on opposite banks in the
  second. The drum layer enters at match point, in the last 30 seconds,
  within four points of victory or when a bank has just one beetle left.
  A gem rings once per point. A knockout, a spill and a protected return
  have separate cues. A beetle sounds on takeoff and again at the actual
  landing, even if a charge or fire has delayed its arrival.
- `bomber-sound mechanisms` renders only the eight workshop mechanism cues.
  Cheese vents in three pops. The shutter rattles open from the marked
  side and gives a short knock on the back. The wind whistle precedes
  the gust by a second. The two parts of the gust travel across the
  stereo field. A sliding spike scrapes to a stop. A charge hitting its
  tip strikes a higher metal note just as it explodes.
- `bomber-sound mix REPLAY.json OUTPUT.wav [seconds]` prints the stereo mix
  at 60 frames per second and reports prominent cues, frame, time and pan.
  The default runs through the result. The optional duration matches an
  excerpt of `bomber-frames replay --at 0 --rate 60` from the same directory.
- `bomber-sound monitor OUTPUT.wav` prints two excerpts. The menu loop wraps
  at 2 s and the battle starts at 5 s. A cut at 6 s takes it to the end of
  the battle loop, with the urgent layer at 8 s, a wrap at 10 s and a
  ten-bomb chain moving left to right at 12 s.

Files use little-endian 16-bit PCM at 24 kHz. Short sounds are mono, the
music stems are stereo. Name them in the theme without the extension.
The melody and harmony in `music.rs` are arranged independently of the drums.
The 80 BPM menu has 24 bars. The 120 BPM jungle battle has 32.
Plucked strings answer the first two bars of wooden mallets. In quiet
moments the effects channel carries a soft rustle and passing wings along
the borders. The last half minute and active charges suppress new passes.
The night post office pairs a felt piano and bass with a faster sorting
rhythm, stamps, paper and desk bells.
Crescent Billiards uses swung eighths at 116 BPM over a walking bass.
Vibraphone and reed trade phrases, leaving space for the short double
contact of a curved rail. The lighter charge strikes a higher note.
Porcelain Baths adds a flute, porcelain bowls and drops on a triplet grid
at 108 BPM. Wet steps accompany the moves, with separate cues for a
splintering pail and a squeaking duck. A live charge at a water curtain
makes a hiss. Pollen hits use two shorter sprays.
Letterpress pairs a slightly detuned tack piano with damped chords and
metal type at 120 BPM. The piano drops an octave in the third phrase.
A second hand press fills the gaps in the last half minute. The sound
of the platen follows the explosion by just over a tenth of a second.
Shadow Theatre trades the same tune between a sliding fiddle and a short
plucked lute. A rising gong opens each eight bars at 112 BPM. The extra
drums fill in between the strokes of the stage band. Listen for the paper
panel blocking the flame and the separate click when the hinge settles.
Egg deliveries pan with the target. The whistle rises in level as the pitch falls. A dry crack or a soft hiss
ends the descent, depending on the event reported by the simulation. Each instrument's
decay wraps into the next cycle, including the room reflections. The urgent
part shares the battle sample index, even when its gain is zero.

Low Tide Docks sets a concertina against plucked strings in a swinging 108 BPM rhythm. A second set of drums answers the first on the short beats. The waves, plank steps and buoy bell belong to the effects bus.

Kite Hill sets a zither and a bamboo pipe over a 3+3+2 bass pattern at 112 BPM. Drum strokes fill the gaps in the urgent layer. The bent low string of a line catch, damp turf, folded paper and the spinning spool use the effects channel.

Rainy Rooftops uses a bronze handpan and low clarinet over brushes at 120 BPM. Both sizes share the same 32 bars. The second layer adds a faster drum pattern in the final half minute. Wet slate steps, jar fragments and the two notes of a gold lantern use the effects channel. Gutter drips wait for a lull. A kick starts with the toe scraping a wet tile. A sideways roll that stops in an open row splashes, with a lighter sound for a quick charge. The first blast keeps its weight and the next blasts within 160 ms recede.

`game/src/sound.rs` chooses sounds from the same events and snapshot as the
renderer. It remembers the power and chain flag of a disappearing bomb,
uses the board's own model selection for the material of a box, and reads
travel and fuse pulses from the characters and bombs. The stereo bus in
`game/src/sound/mix.rs` applies level and speed variation, crossfades,
equal-power panning, music ducking, a voice limit and a soft peak ceiling.
Successive menu steps soften while a recent tap is still sounding. Confirm
and back keep their original levels. The extra rhythm layer fades out as
soon as the round ends.
