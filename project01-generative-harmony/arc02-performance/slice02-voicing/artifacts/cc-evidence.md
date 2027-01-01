# CC evidence — slice02 voicing

## Intake
Current assignment cc-prompt.md (planning 318eaef); source feat/arc02-performance clean at eab5f8fd7865fcc28a71ef61c7601bde2806f425. Planning project/arc plans and ledgers, slice packet and accepted slice01 records inspected. Reviewed engine clock/decision ownership, UI integration, rhythm and walk controls, mt-rs voice leading and chord/note APIs, repository build and documentation, Rust guidance. Source owns only this feature worktree/index. Sibling mt-rs 4fdcd42d and Oxurack f1681f49 remain read-only. No host controls or installation.

Readback: prepare finite registered candidates from original chord members; choose targets with mt-rs minimum movement and stable deterministic ties. Advance four independently delayed lanes after harmony, keep articulation intent separate, preserve active versus pending seed. Validate input before mutation and keep runtime fixed-size. Prove exact delayed bass, skips, cycles, allocation and UI, then native gates and capture. Silent slice, no note renderer. CDC owns acceptance.

## Implementation and attempts
Source candidate 8b1ec0c08e5f24585f64523beb7da5ee1f02a26d on feat/arc02-performance, clean. Both attribution trailers included. The feature worktree/index was relinquished after commit.

An initial staged crate-root filename collision produced missing UI-module errors in cargo test. Restored the engine root from the baseline and retained its two voicing declarations. A fixture type inference error and an allocation-test delimiter error were corrected. The first constructed coincidence/crossing test overconstrained the observed transitions. A bounded table-state fixture now establishes shared keys and verifies stable lane adoption. The first make check stopped at Clippy manual_is_multiple_of. After correction, the next run exposed a pointer test failure because the scrolling window initially clipped the monitor. Set the window's initial height explicitly and retained vertical scrolling for small windows. The first native captures showed the same clipping; the final capture shows the complete monitor. No test was suppressed.

## Final gates
- cargo fmt --all and make check passed. make check included fmt --check, Clippy all targets with -D warnings, and 43 tests: 3 engine unit, 2 allocation, 12 performance, 4 voiced performance, 22 UI. Zero ignored or failed.
- Both locked engine examples ran. voiced_walk printed the exact delayed-bass fixture and RootPosition/Close/Open targets at pulses 56 and 112. Its final version additionally prints the first eight DAC decisions.
- make check-clap passed signed bundle verification and two instances, Cocoa support, stereo in-place and separate buffers.
- make check-editor passed two Cocoa editors, host subclass hit testing, hide, destroy and reopen, plus the CLAP checks.
- make app built and signed the standalone bundle. rustc 1.100.1 (20ddd0171 2026-11-25).
- Native capture: cargo run --locked -- --study walk --rhythms --windowed --preview /private/tmp/hg-v2/voices.png. Inspected framebuffer and retained as artifacts/voices.png. It shows initial Dm7, Close, C3–C5, four aligned lanes and unpatched routes. Real pointer tests exercise controls and restart. The image does not claim audio or a running host.

## Proof boundaries
The exhaustive test independently enumerates candidate classes and compares every prepared transition against actual minimal_movement costs and tie ranking in all three modes at the default register. Seven windows and three modes are exercised through 112 decisions with all current/target keys bounded. At pulses 56/112, member 1 returns with Close 48/50/53/57 and Open 48/50/57/65; RootPosition 50/53/57/60. This is not a whole-voicing period claim.

Real-engine tests reproduce the exact delayed bass at subdivisions 0/4/8/9/10, legato pitch equivalence, obsolete-target skipping at 18, each independent lane, fanout and default recovery. A table-state fixture checks shared keys without reidentification. The allocation guard covers 4,000 voiced ticks including holds, changes, independent and simultaneous pulses, and snapshots, with zero allocations/frees. The existing deliberate allocating control still detects both operations. Preparation is outside the guard.

No note rendering, CLAP note effect, host installation or listening was performed. These remain later slice/root-owned gates. CDC independently accepts the candidate.
