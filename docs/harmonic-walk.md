# Explore a generative harmonic walk

The Walk study connects a visual clock, a seeded Turing Machine, a harmonic
space, a walk and a pitch circle. The standalone and CLAP editors share the
controls. The patch produces silent visual values. The CLAP plug-in continues
to pass stereo audio through unchanged.

The shared clock now uses four sixteenth subdivisions per quarter, with one
default harmonic decision per quarter. Open **Rhythm patch** to route the
independent sources and inspect the registered voice lanes. See the
[performance guide](performance.md) for the current clock, routing,
voicing controls and Rust examples.
Use `cargo run --locked -- --renderer --windowed` to open the silent note
renderer alongside the rhythm patch. The performance guide explains the
preview gates, timed events and cleanup controls.
The separate native Notes product is built with `make check-notes-clap`.
See the [Zebra performance lesson](zebra-performance.md) for host routing
and the [performance guide](performance.md) for current limits.

## Prepare local checkouts

The workspace was tested with Rust 1.100.1 and the macOS Command Line Tools.
Earlier toolchains have not been validated. The locked egui and eframe
dependencies declare Rust 1.95 as their own minimum.

Cargo resolves two Rust libraries from sibling directories named `mt-rs`
and `oxurack`. Use local Git repositories containing the revisions below.
Set `HG_REPO`, `MT_REPO` and `OX_REPO` to their local paths. Select the
Harmonic Grid revision containing this guide in `HG_REV`. Run in an empty
directory to leave existing checkouts untouched.

```sh
git clone --no-hardlinks "$HG_REPO" harmonic-grid
git -C harmonic-grid checkout --detach "$HG_REV"
git clone --no-hardlinks "$MT_REPO" mt-rs
git -C mt-rs checkout --detach 4fdcd42d8403995258faa91d58588c58fd5420b2
git clone --no-hardlinks "$OX_REPO" oxurack
git -C oxurack checkout --detach f1681f49e3e3174d04fbc7f2e39b5cdc7e2611d7
cd harmonic-grid
cargo check --workspace --locked
```

The pinned commits must already exist in the supplied repositories. Cargo
also needs its locked registry dependencies available, or network access to
download them. Use `--offline` when the required registry packages are cached.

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

- **Start** runs the visual clock at four subdivisions per quarter. **Stop**
  pauses it. **Step** advances one quarter and reanchors the clock while running.
- Changing the relation or start chord rebuilds the session with the active
  seed. Edit the seed and click **Restart** to apply it. Restart reconstructs
  the engine and clears the trace.
- Length and base q changes apply on the next pulse. **Lock q=0** suppresses
  inversion and LFO modulation while retaining the base q. The optional sine
  LFO varies q over 32 pulses. Unlock to see the effect in the visual trace.
- The latest eight rows are shown with the total decision and dropped counts.
  The engine retains 256 observations and continues running as older rows roll
  out. Switch away from Walk to stop it, and switch back to retain the session.

Drag dotted headers to move modules in 16-point increments. Drag the paper
to pan, scroll to zoom and use **Home** or the centre button to recover the
layout. Use tab 5 for Walk. The other four studies remain available.

The clock is a UI scheduler, with at most one pulse per frame and no catch-up
after a long gap. It has no sample-accurate host transport, audio or MIDI
output. Editor state is per instance and is not saved in a host project.
The stereo preview editor uses the same local controls at 1120 × 720 points.
The Notes editor instead controls the host parameters and displays published
performance state. Its clock follows host transport.
