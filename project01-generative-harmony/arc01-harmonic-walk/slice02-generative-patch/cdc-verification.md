# CDC verification — Slice 02

Reviewer: CDC `/root/cdc`, approved GPT-6.1 Sol high context, independent of CC `/root/cdc/cc`. Verdict: accepted at Harmonic Grid `d5c32cd707ab4fd8d93c2a0287e4c550cd5d6de4`, base `910a4de35304e5420558e03990b3471e9d3b896e`. Inputs: accepted mt-rs `4fdcd42d8403995258faa91d58588c58fd5420b2`, Oxurack `f1681f49e3e3174d04fbc7f2e39b5cdc7e2611d7`. Current assignment iteration06, all six G rows accounted for. CC relinquished source/index; worktree clean before and after reviewer checks.

## Source, intake and corrections

Read the complete13-file feature diff, all model/view/input tests, existing Grid/Canvas/View/Study/CLAP boundaries and governing plans/prompts. Read CC's full intake/readbacks, execution evidence, canonical closing report and ledger. Public walk and engine are the actual pinned Rust implementations; source dependencies use ordinary sibling paths. No audio process change, host transport, MIDI output, rack feature, Bitwig change, install or external publication entered the diff. AGENTS.md contains only the approved durable planning pointer/facts.

Confirmed fixes: automatic tick readouts now follow control/update ordering in the same rendered frame; pending seed survives relation/start reset until explicit Restart; default Space cable is visible in the TM/Circle gap and arrives at a separate Walk input; global numeric/Home/F/Escape actions defer to the real seed editor; compact toolbar avoids the680-point tab/zoom overlap. Real engine and real egui input/rendered-text tests discriminate these cases. Review of the final delta found no new blocking issue. Three source repair requests were addressed in two correction commits/passes after the initial implementation; earlier numbered files were author/Operator clarifications, preserved separately. Initial lint/test API/expectation failures and pre-fix image observations remain in CC evidence.

Library identity is preserved by an owned fixed HarmonicWalk<CommonPracticeSpace>. Controls select a real graph neighbour or explicit hold from actual engine gate/DAC outputs. Trace retains before/after indices, pre-decision choices and complete StepOutputs. The UI keeps complete provenance for4096 pulses then stops before any further engine tick; the latest8 rows are explicitly a display subset. The pulse-time LFO, lock, seed restart and visual scheduler are outside the audio callback. Source inspection of all study transitions confirms separate saved canvas states and stop-on-leaving-Walk behavior.

## Independently reproduced checks

All commands below exited0 against the exact candidate, rustc1.100.1. This is separate execution from CC's attestation.

| Check | Observation and evidence |
|---|---|
| `make check` | Formatting/strict all-target workspace Clippy;25 UI tests passed,0 failed/ignored; other test groups contain0 tests. /private/tmp/cdc-hg-check.log |
| `make check-clap` | Signed bundle loaded; two instances, Cocoa support and stereo separate/in-place buffers pass. /private/tmp/cdc-hg-clap.log |
| `make check-editor` | Actual Cocoa two-editor host hit testing, hide/destroy/reopen and stereo checks pass. /private/tmp/cdc-hg-editor.log |
| `make app` | Release app built and locally signed, no install. /private/tmp/cdc-hg-app.log |
| `cargo run --locked -- --study walk --windowed --preview /private/tmp/cdc-hg-final.png` | Real1120×720-point native framebuffer captured; all five panels/current Dm7/choices/controls/circle and separate visible incoming wires inspected. /private/tmp/cdc-hg-preview.log |
| `cmp /private/tmp/cdc-hg-final.png .../artifacts/harmonic-walk.png` | exit0, independently captured final framebuffer byte-identical to retained CC image |
| Ordinary local `git clone --shared` sibling assembly | /private/tmp/cdc-hg-assembly/{harmonic-grid,mt-rs,oxurack}; all three HEADs exactly match candidate/input hashes above; no source-worktree aliases in the cloned layout |
| `cargo check --workspace --locked --offline` in cloned HG | All workspace products check against the sibling clones; cached dependencies reused through reviewer-owned target after CC return. /private/tmp/cdc-hg-assembly.log |
| `cargo tree -i oxurack-mod-turingmachine -e features --locked --offline` and analogous mt query in clone | Real engine has no rack/MIDI-I/O activation; mt-rs only default features; manifests contain no absolute or unpublished Git dependency |

The25 tests include original study controls and layout assertions, default golden DAC/gate/history/current pitches, explicit and no-choice holds, real-engine replay/parameter/seed comparisons, lock/LFO phases, clock pause/gap/manual equivalence, full-session guard, pointer control sequence, two-instance isolation, automatic-frame readout text, real seed Key/Text input and narrow-toolbar hit regions. The golden visits are `[1,3,5,3,3]`; projected pitches after the fourth pulse are Fmaj7 classes `[0,4,5,9]`. No period inference is exposed or claimed.

## Row disposition and bubble-up

Opening rows6; CC row walk6; independently accepted rows6. G1: clone assembly/features/manifests reproduced. G2: actual model/rendered frame/native image and preserved provenance reproduced. G3: all seed, parameter, scheduling and session controls reproduced. G4: old positive tests retained and actual standalone/CLAP/editor gates reproduced. G5: complete source teaching read, links/commands usable through ordinary sibling local checkouts; tested compiler is distinguished from untested earlier MSRV. G6: all required real gates, scope/commit trailers and protected checkout boundaries verified.

Artifact inventory exactly `artifacts/cc-evidence.md` and `artifacts/harmonic-walk.png`. Temporary reviewer logs/image are distinct independent observations summarized here; no extra product or repository helper was introduced. All13 source paths match the allowed set; three HG commits and the mt-rs commit carry both required trailers. Primary HG remains clean main910a4de; primary mt-rs remains release/0.10.x a1f49957 with only original untracked oth4/; Oxurack remains clean mainf1681f49.

Slice02 delivers the planned shared visual patch as local reviewable commits and app/CLAP bundles in its dedicated feature worktree. No scope drop or structural arc change is required. Arc composition remains a separate fresh independent gate; this slice acceptance does not close it. Limits remain UI scheduling, silent output, editor-only unsaved state, no host sync/MIDI/voice leading/installation. Retrospective: [cdc-retrospective.md](cdc-retrospective.md).
