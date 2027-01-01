# Slice04 Part A — early native candidate

Source `d2526547f99224a924e7a5990561addcbc9894cd` on
`feat/arc02-performance`, parent `aa75943f355158312f09319b3377fcd4890dfef8`.
The source/index are clean and relinquished for CDC verification. This is
the early trial boundary, with Part B and whole-slice acceptance still open.

## Bundle

The signed normal bundle is
`.worktrees/arc02/harmonic-grid/target/Harmonic Grid Notes.clap` under the
harmonic-grid repository. Its executable is
`Contents/MacOS/harmonic-grid-notes-clap`, SHA256
`97b260b7d055ac7ef0da60b16fa0701665243fed0bb90692745a2faee2b73a12`.
CLAP ID and bundle identifier are `org.music-comp.harmonic-grid.notes`.
The arm64 build is ad-hoc signed and passed strict codesign verification.
The existing Harmonic Grid preview ID and stereo behavior remain unchanged.

Root can verify the source and bundle in the source worktree with

```sh
git rev-parse HEAD
shasum -a 256 "target/Harmonic Grid Notes.clap/Contents/MacOS/harmonic-grid-notes-clap"
codesign --verify --strict "target/Harmonic Grid Notes.clap"
```

For the root-owned installation trial, copy the verified bundle to
`$HOME/Library/Audio/Plug-Ins/CLAP/Harmonic Grid Notes.clap` using `ditto`.
Close any existing Notes instance before replacing its bundle. Verify the
destination signature and executable hash, then rescan CLAP in Bitwig if
needed. No installation or host action was performed by CC.

## Trial

Insert Harmonic Grid Notes before Zebra on the isolated instrument track.
At 60 BPM, 48 kHz and 512 samples, leave transport stopped, set Arm on and
Bypass off, and start playback. The default routes are Harmony 1,
Articulation 2, Voice 1 source 3, and Voice 2–4 source 0. The Performance
remote page and normal host parameters expose those eight controls.
Initial D3/F3/A3/C4 starts at relative sample 0. At sample 48000 the
Fmaj7 target leaves the bass waiting. At 96000 the adopted D7sus4 changes
53 to 55. At 108000 the four notes reattack. At 120000 the bass changes
50 to 52. Set Articulation source to 0 and restart for legato.
Stop, disarm or bypass to release notes. If no notes arrive, check the
host's beat/tempo transport, Arm, Bypass and instrument routing.

The generator has no audio ports, no note input and one native CLAP output.
It requires a valid host beat position and 30–240 BPM. Supported sample
rates are 8–384 kHz and blocks up to 8192 samples. It has no editor yet.
Activation prepares 64 fresh seeded starts. The 65th start cleans notes and
stops new attacks until reactivation. An ongoing epoch continues beyond the
observation limit. Part B owns background refill, the full settings and GUI,
and further acceptance proofs.

## Gates

`make check`, `make check-clap`, `make check-editor`, `make app`,
`make check-notes-clap` and `make check-notes-clap-rt` passed. All three
locked Rust examples passed. The real signed Notes ABI checker exercised
metadata/ports/remote controls, independent instances, ten exact buffer
partition traces, live route and tempo changes, mixed transport splits,
stop/seek/loop/bypass/reset, eight partial rejection positions, missing
output, and 64 starts plus safe exhaustion. The separate debug-assertion
bundle ran the same ABI suite with the allocation guard enabled.
See artifacts/cc-evidence.md for attempts and source boundaries.
