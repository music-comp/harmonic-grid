# Explore a generative harmonic walk

The Walk study connects a visual clock, a seeded Turing Machine, a harmonic
space, a walk and a pitch circle. The standalone and CLAP editors share the
controls. The patch produces silent visual values. The CLAP plug-in continues
to pass stereo audio through unchanged.

## Prepare local checkouts

The workspace was tested with Rust 1.100.1 and the macOS Command Line Tools.
Earlier toolchains have not been validated. The locked egui and eframe
dependencies declare Rust 1.95 as their own minimum.

Place the candidate checkouts in sibling directories named `harmonic-grid`,
`mt-rs` and `oxurack`. For this local candidate, the accepted mt-rs source is
`4fdcd42d8403995258faa91d58588c58fd5420b2` on `feat/harmonic-walk`.
Oxurack is `f1681f49e3e3174d04fbc7f2e39b5cdc7e2611d7`. These are the
locally validated inputs. The mt-rs candidate has not been published or
pushed by this work. From the parent of your candidate `harmonic-grid`
checkout, clone local repositories containing those commits. Replace the
two source paths below with your available local repository paths.

```sh
git clone /path/to/local/mt-rs mt-rs
git -C mt-rs checkout --detach 4fdcd42d8403995258faa91d58588c58fd5420b2
git clone /path/to/local/oxurack oxurack
git -C oxurack checkout --detach f1681f49e3e3174d04fbc7f2e39b5cdc7e2611d7
cd harmonic-grid
cargo check --locked
```

From `harmonic-grid` run

```sh
cargo run --locked -- --study walk --windowed
```

## Try four pulses

The fresh study is stopped at Dm7 in C Ionian sevenths, with OneClassApart,
seed 42, length 16, q 0.5 and LFO off. Click **Step** four times. The raw
DAC bytes are 63, 127, 255 and 254. The first three gates move to Fmaj7,
Am7 and Fmaj7. The fourth gate holds Fmaj7. The trace shows before and after
chords, and the pitch circle highlights the current chord's pitches.

The choices above the trace describe the current chord. For OneClassApart,
a high gate moves up a diatonic third below byte 128 or down a third at
128 and above. Other relations select from ascending choices using
`floor(byte * number_of_choices / 256)`. A low gate or an empty choice
list produces a hold.

## Explore the controls

- **Start** runs the visual clock at four pulses per quarter. **Stop** pauses
  it. **Step** advances once and reanchors the clock while running.
- Changing the relation or start chord rebuilds the session and stops it.
  Edit the seed and click **Restart** to apply it. Restart reconstructs the
  engine, clears the trace and replays from the selected start on the next step.
- Length and base q changes apply on the next pulse. **Lock q=0** suppresses
  inversion and LFO modulation while retaining the base q. The optional sine
  LFO varies q over 32 pulses. Unlock to see the effect in the visual trace.
- The latest eight rows are shown with the full pulse count. After 4096 pulses
  the session stops. Click **Restart** to begin again. Switch away from Walk
  to stop it, and switch back to retain the session.

Drag dotted headers to move modules in 16-point increments. Drag the paper
to pan, scroll to zoom and use **Home** or the centre button to recover the
layout. Use tab 5 for Walk. The other four studies remain available.

The clock is a UI scheduler, with at most one pulse per frame and no catch-up
after a long gap. It has no sample-accurate host transport, audio or MIDI
output. Editor state is per instance and is not saved in a host project.
The CLAP editor uses the same controls at 1120 × 720 points.
