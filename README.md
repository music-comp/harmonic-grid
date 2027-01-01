# Harmonic Grid

A visual, modular environment for exploring musical systems through mathematical analysis and algorithmic composition.

![Pitch circle with four selected pitches and an adjustable OKLCH palette on graph paper](docs/pitch-circle.png)

## First canvas

This native Rust prototype explores snap spacing, contrast and colour in a single draggable module. The pitch circle is visual only. It starts with C, E, G and B selected. Edits last for the current session.

On macOS with Rust and the Command Line Tools installed, run `make app` and open **target/Harmonic Grid.app**. The build is signed locally for development. Use `cargo run --locked -- --windowed` for a quick windowed build or `make check` for formatting, Clippy and tests.

- Press **F** to toggle full screen or **Esc** to return to a window.
- Drag the paper to pan. Scroll to zoom around the pointer. Click the percentage for actual size and the target icon to centre the module.
- Drag the dotted header to move the module in 16-point increments. Each 80-point square has five subdivisions on each axis.
- Click a pitch or its inner point to change the selection. **Reset** restores both the pitches and the palette.
- Adjust hue to rotate twelve colours at 30° intervals. Adjust chroma and lightness to compare the colours against the dark surfaces. Click a swatch to copy its sRGB hex value.

## Colour checks

The starting palette uses OKLCH lightness 79%, chroma 0.160 and a first hue of 18°. The renderer reduces chroma at a fixed lightness and hue to stay inside sRGB. Some swatches will therefore reach their maximum chroma before the slider reaches its end.

At the default surface colours the opaque module border measures 3.41:1 against the major grid line and 3.78:1 against the panel. Secondary text measures 7.16:1 on the header. These are calculated sRGB pairs. The tests also sample accent colours across the slider ranges. They do not establish accessibility for every rendered state or display.

Capture the app's own canvas to a new file with `cargo run --locked -- --preview example.png --windowed`. Omit `--windowed` to capture at full-screen size.
