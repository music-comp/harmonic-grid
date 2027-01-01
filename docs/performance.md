# Explore the shared performance clock

Run the standalone study from the workspace with

```sh
cargo run --locked -- --study walk --rhythms --windowed
```

The Rhythm patch window exposes six sources and six destinations. Close it
with its title-bar close button and reopen it from **Rhythm patch** in Walk.
The editor is a silent visual study. It does not send MIDI or generate audio.

## Follow the clock

One quarter note contains four sixteenth subdivisions. Subdivision zero
shows the starting chord without consuming a harmonic decision. By default,
Harmony makes one decision at each positive quarter boundary. Click **Step**
four times to see DAC bytes 63, 127, 255 and 254 and targets Fmaj7, Am7,
Fmaj7 and Fmaj7. **Start** advances the visual clock one subdivision at a
time. **Stop** pauses it. The display skips catch-up after a long or backward
frame gap. Changing the start or relation resets the session with the active
seed. **Restart** applies the pending seed.

## Patch independent rhythms

Select a source on the left and click a destination on the right, or drag
the source to the destination. A source can feed several destinations.
The × beside a destination disconnects it. **Clear routes** restores default
destination behavior while retaining source settings. **Reset patch** also
restores the source settings.

Harmony advances the decision engine once when its pulse is due. Articulation
and Voice 1–4 have independent pulse masks and cannot advance Harmony.
Unpatched voices follow each new harmony target immediately. Unpatched
Articulation has no pulse. At subdivision zero the starting target is
available without a harmonic decision.

Choose Division for a period and phase, Euclidean for hits, steps and forward
rotation, or Turing for a register bit (0 is newest). Each Turing source
has its own seed, physical length and inversion probability q. It advances
on every subdivision independently of its connections. Editing a source
reprepares that source alone. Divisions and Euclidean patterns keep their
phase against the common clock.

## Inspect the Rust engine

```sh
cargo run --locked -p harmonic-grid-engine --example rhythm_walk
```

The example routes Voice 1 to the third source, then prints bounded source
and destination masks and actual harmonic decisions. The engine retains the
latest 256 decisions. Its snapshot reports the total, first retained sequence
and dropped count. Playback continues when observations roll out of the ring.
The Walk panel shows the latest eight as a subset.

The shared engine owns the original mt-rs catalogue and a fixed cursor.
The finite mt-rs HarmonicWalk retains its full history for other uses.
Preparation, restart and source edits may allocate. Prepared ticks, block
scheduling and snapshots use bounded storage. The block scheduler converts
constant-tempo quarter positions to causal sample offsets in half-open blocks.
Host transport, note rendering, saved host state and audible output remain
future work for this study.
