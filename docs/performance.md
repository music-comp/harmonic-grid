# Explore the shared performance clock

Run the standalone study from the workspace with

```sh
cargo run --locked -- --study walk --rhythms --windowed
```

The Rhythm patch window exposes six sources, six destinations and the
registered voice monitor below them. Close it with its title-bar close button
and reopen it from **Rhythm patch** in Walk. On a small window, scroll within
the patch to reach the monitor. This study is silent. It sends no MIDI and
generates no audio. The monitor shows intentions and pitches, with gates
reserved for the future note renderer.

## Follow the clock

One quarter contains four sixteenth subdivisions. Subdivision zero initializes
the starting chord without consuming a harmonic decision. By default Harmony
makes one decision at each positive quarter boundary. Click **Step** four
times to see DAC bytes 63, 127, 255 and 254 and targets Fmaj7, Am7, Fmaj7
and Fmaj7. **Start** advances the clock one subdivision at a time. **Stop**
pauses it. Long or backward frame gaps reanchor the display. Changing the
start or relation resets the session with the active seed. **Restart** applies
the pending seed.

## Patch independent rhythms

Select a source on the left and click a destination on the right, or drag
the source to the destination. A source can feed several destinations.
The × beside a destination disconnects it. **Clear routes** restores default
destination behavior while retaining source settings. **Reset patch** also
restores source settings.

Harmony advances the decision engine once when its pulse is due. Articulation
and Voice 1–4 have independent pulse masks and cannot advance Harmony.
Unpatched voices follow new targets immediately. Unpatched Articulation has
no pulse. At subdivision zero the starting target is available without a
harmonic decision.

Choose Division for a period and phase, Euclidean for hits, steps and forward
rotation, or Turing for a register bit (0 is newest). Each Turing source has
its own seed, physical length and inversion probability q. It advances on every
subdivision independently of its connections. Editing a source reprepares that
source alone. Divisions and Euclidean patterns retain phase against the clock.

## Inspect the registered voices

The Pitch Circle shows the original catalogue chord's pitch classes. The
registered monitor shows each stable voice's current pitch > latest target.
A **Waiting** lane has a different current pitch from its target. Voice
numbers remain attached to lanes even when delayed notes coincide or cross.
A pulse adopts only the latest target for its own lane. Articulation exposes
an intent and leaves pitches unchanged. Harmony is resolved first, then due
voices adopt their targets, then articulation intent is reported.

Choose **Root position**, **Close**, or **Open** and an octave window from
C0–C2 through C6–C8. C4 is MIDI key 60. The default C3–C5 window and Close
start at D3 F3 A3 C4. Changing mode or window restarts with the active seed
and aligns all lanes. Contrary motion and custom voice constraints remain
future strategies.

To reproduce the delayed bass, leave the defaults at seed 42, length 16,
q 0.5, LFO off and 1 class. Connect source 1 to Harmony, source 2 to
Articulation and source 3 to Voice 1. Start the clock and observe:

| Subdivision | Catalogue | Target MIDI keys | Current MIDI keys |
|---|---|---|---|
| 0 | Dm7 | 50 53 57 60 | 50 53 57 60 |
| 4 | Fmaj7 | 52 53 57 60 | 50 53 57 60 |
| 8 | Am7 | 52 55 57 60 | 50 55 57 60 |
| 9 | Am7 | 52 55 57 60 | 50 55 57 60 |
| 10 | Am7 | 52 55 57 60 | 52 55 57 60 |

At 8 the current pitches form D7sus4, a temporary combination outside the
selected walk. At 9 articulation alone leaves the waiting bass in place.
Disconnect Articulation for the legato comparison. The pitch streams stay
identical. A later voice pulse skips any obsolete intermediate target.

## Run the Rust examples

```sh
cargo run --locked -p harmonic-grid-engine --example rhythm_walk
cargo run --locked -p harmonic-grid-engine --example voiced_walk
```

The second example prints the fixture and observations at harmonic pulses 56
and 112. With length 8, q 0 and Lock enabled, the DAC bytes repeat
3f, 7e, fc, f9, f3, e7, cf, 9f. At pulses 56 and 112 the original member
is Dm7. Close targets 48 50 53 57, Open targets 48 50 57 65, and Root
position returns to 50 53 57 60. Open begins at 48 53 57 62. These
observations establish the stated points in the bounded register. They
do not establish a whole-voicing period of 56.

## How targets are prepared

The original mt-rs catalogue owns the chord identities. Root position uses
ascending thirds from the lowest root in the window. Close enumerates four
distinct chord classes within 12 semitones. Open uses spans of 13–24
semitones. Preparation evaluates candidates with mt-rs minimum movement,
then breaks ties by the number of moving voices and lexicographic keys.
The assignment uses the previous complete target, so delaying a lane cannot
change future target selection.

One mode and window has at most 256 prepared target states. The immutable
heap table stores the selected transition to each of seven members. Runtime
adoption and snapshots use fixed-size state and perform no allocation,
candidate search or note construction. Preparation and configuration changes
may allocate. The observation ring retains 256 decisions while the clock
continues. Host transport, note ownership, MIDI and audible output remain
future work.
