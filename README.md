# Harmonic Grid

A visual, modular environment for exploring musical systems through mathematical analysis and algorithmic composition.

![Two independently rooted fifths feeding a pitch circle](docs/voice-recipe.png)

## Native mock-up

The standalone app and CLAP plug-in share the same interactive Rust studies in `crates/ui`. Cables show connections between modules. The studies run locally without MIDI or audio generation.
The default Walk study connects a visual clock, the Oxurack Turing Machine,
and an mt-rs harmonic walk to a live pitch circle. It produces silent visual
values. Build with the local sibling checkouts described in the
[harmonic walk guide](docs/harmonic-walk.md).

## Try it in Bitwig on macOS

Run `make install-clap` to build, locally sign and test the preview, then install it in `~/Library/Audio/Plug-Ins/CLAP/Harmonic Grid.clap`. To build and test without installing, run `make check-clap`. Close existing preview instances before replacing the bundle.

In a new Bitwig project, click **+** on an audio track, find **Harmonic Grid** under audio effects and toggle **Show Plug-in Window**. If the device is missing, open **Settings → Locations → Plug-in Locations**. Add `~/Library/Audio/Plug-Ins/CLAP` if only the system folder is listed, or rescan the user folder if it is already there.

The plug-in passes stereo audio through unchanged. It has no automatable parameters and does not save the preview in the project.

The separate **Harmonic Grid Notes** CLAP generates native note events. Build
and check the signed local bundle with `make check-notes-clap`. Performance,
Walk, Voicing, Renderer and six Source pages are available through the host.
The fixed-size Notes editor shares the interactive patch and displays
published performance state. See the
[performance guide](docs/performance.md) for routing, transport and current
preparation limits. The [Zebra performance lesson](docs/zebra-performance.md)
walks through the articulated and legato comparisons using host controls.
The Notes bundle generates no audio. Build it with `make check-notes-clap`
to obtain `target/Harmonic Grid Notes.clap`.

The editors use fixed 1120 × 720 point windows. The preview keeps local visual
state. Notes controls are normal host parameters saved with the project.
Each device has independent state. Use the on-screen canvas controls if the
host intercepts keyboard shortcuts.

## Standalone app

On macOS with Rust and the Command Line Tools installed, run `make app` and open **target/Harmonic Grid.app**. The build is signed locally for development. Use `cargo run --locked -- --windowed` for a quick windowed build or `make check` for formatting, Clippy and tests.

For the generative patch, run `cargo run --locked -- --study walk --windowed`.
Click **Step** four times to follow the seeded trace. See the [walk guide](docs/harmonic-walk.md) for setup and controls.
Open the independent source and destination sockets with
`cargo run --locked -- --study walk --rhythms --windowed`.
The [performance guide](docs/performance.md) explains routing, registered
voice targets and the silent Rust examples. The Rhythm patch includes the
voice monitor and its mode and register controls.
Open `cargo run --locked -- --renderer --windowed` to inspect the silent
note renderer, its working gate controls and the bounded event log. The
performance guide includes the delayed-bass and legato comparison.
Press **F** to toggle full screen or **Esc** to return to a window. These controls are exclusive to the standalone app.

## Shared controls

Choose a study in the toolbar or press its number.

1. **Voice recipe** starts with two fifths. Change C4 to C#4 and watch G4 follow it while E4 and B4 stay put. Try the same edit with the thirds chain. The extra outlines mark independent voices.
2. **Neighbours** starts on Dm7. Move one voice by a semitone, then compare the eight example moves with the single move available among seventh chords in C major. **Hold Dm7** restores the original.
3. **Rhythm** distributes pulses across 4–20 steps. Rotate the pattern and compare the strip with the circle. The numbers underneath give the distances between successive hits, including the wrap back to the first. Above eight pulses the display switches to a count.
4. **Palette** opens the original pitch-circle editor. Its colour settings carry over to the pitch studies.
5. **Walk** runs the seeded visual patch. Changing the relation or start resets the session. **Restart** applies an edited seed.

Drag the paper to pan and scroll to zoom around the pointer. Click the percentage for actual size and the target icon or **Home** to centre the view.

Drag dotted headers to move modules in 16-point increments. Each 80-point square has five subdivisions on each axis. The first three studies share a 288 × 288 source and a 240 × 288 display. Walk has its own layout. Switching studies retains their controls.

## Palette

![Pitch circle with four selected pitches and an adjustable OKLCH palette on graph paper](docs/pitch-circle.png)

- Click a pitch or its inner point to change the selection. **Reset** restores both the pitches and the palette.
- Adjust hue to rotate twelve colours at 30° intervals. Adjust chroma and lightness to compare the colours against the dark surfaces. Click a swatch to copy its sRGB hex value.

## Verification

`make check` exercises the whole workspace, including pointer interactions and instance isolation. `make check-clap` loads the signed bundle, creates two instances, checks support for an embedded Cocoa editor and compares both channels at 48 kHz with 1, 63, 256 and 512 frames, using both separate and shared input/output buffers.

In a graphical macOS session, `make check-editor` also attaches two editors to Cocoa windows, checks pointer hit testing with a temporary host subclass, then hides, destroys and reopens both editors. This covers a crash seen with baseview 0.1.4 in Bitwig. Check the actual controls in Bitwig after changing the window backend.

## Colour checks

The starting palette uses OKLCH lightness 79%, chroma 0.160 and a first hue of 18°. The renderer reduces chroma at a fixed lightness and hue to stay inside sRGB. Some swatches will therefore reach their maximum chroma before the slider reaches its end.

At the default surface colours the opaque module border measures 3.41:1 against the major grid line and 3.78:1 against the panel. Secondary text measures 7.16:1 on the header. These are calculated sRGB pairs. The tests also sample accent colours across the slider ranges. They do not establish accessibility for every rendered state or display.

Capture the app's own canvas to a new file with `cargo run --locked -- --study walk --preview example.png --windowed`. Choose `recipe`, `neighbours`, `rhythm`, `palette` or `walk`. Omit `--windowed` to capture at full-screen size.
