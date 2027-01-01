# CC slice 01 evidence

## Intake

Read cc-prompt.md, slice-plan.md and ledger.md in full, arc-plan/ledger, project-plan/ledger and planning/source AGENTS. Source clean at 7371718277d13e1b245ebbf9c9e898335be483e5 on feat/arc02-performance. Required source files inspected in full: UI walk, walk_view, studies, lib, interactions, canvas, patch; manifests, Makefile, README and walk guide. Read mt-rs space/walk/common_practice contracts and Oxurack engine constructor, reset, setters, tick/readouts, outputs and quantizer search. Read collaboration-framework and rust-guidelines entrypoints, engineering prompt intake/readiness, API-02/06/20/23/27, PF-13–16, US-01–03, and software-design units/valid models and boundaries/knowledge. No structured-data query was assigned.

## Contract readback

The prompt's binding timebase is one subdivision per sixteenth, initial frame at zero without a harmony decision. Generate all six independent sources before coalescing destination pulses. Default quarter harmony acts at positive multiples of four. The original mt-rs catalogue and graph retain identity and sorted adjacency; a fixed cursor and 256-event ring replace growing finite walk history. Oxurack engine construction allocates, while tick/readout and quantizer scanning are allocation-free. Reseeding prepares a new engine; reset alone cannot replay its RNG. Source edits validate before mutation and cannot rewind other streams. Pending harmonic seed applies on explicit restart only. A pure causal block scheduler validates before writing. UI owns presentation and visual gap handling through shared clock rules. Tests must include real socket input, exact golden and long-run reference streams, allocation detection, buffer partitions and all native gates. The screenshot captures actual patch view. No note output, host operations or sibling mutations are authorized.

## Current assignment and source

Read clarifications 01 and 02, current slice plan and ledger, original
`git show 7371718:crates/ui/src/walk.rs` and current engine allocation/performance
and UI walk tests. Iteration 01 authorizes the real standalone `--rhythms`
entrypoint. Iteration 02 retains the original positive regression oracles.
Source eab5f8fd7865fcc28a71ef61c7601bde2806f425 is clean on
feat/arc02-performance, based on 7371718277d13e1b245ebbf9c9e898335be483e5.
Both attribution trailers present. Read-only inputs mt-rs
4fdcd42d8403995258faa91d58588c58fd5420b2 and Oxurack
f1681f49e3e3174d04fbc7f2e39b5cdc7e2611d7 verified before final gates.
mt-rs primary retained its original untracked oth4/; Oxurack remained clean.

## Regression mapping

The old walk.rs golden fixture/restart maps to engine golden and replay tests.
Semitone isolation and RootFifth 1→4/63, seed 99 contrast and the exact
length-eight locked sequence map to engine integration tests. LFO quadrants
and live lock/length/q changes compare real Oxurack output without extra
draws. UI tests preserve pending seed across selection and explicit restart,
real seed text ownership and pause/manual reanchor/gap/BPM/restart. The old
4096-stop test is superseded by the 20,001-tick, 5,000-decision real-engine
oracle, with exact 256-entry retention and drop count. Clock tests compare
120 and 137 BPM partitions 1/63/256/512/1024, plus tempo change and atomic
invalid/capacity results. Unpatched voices are due at zero and each harmony
opportunity. Real pointer tests connect, fan out, drag, disconnect, reset and
edit rotation. The allocation guard detects its deliberate allocation/free
control and observes zero in the prepared loop.

## Attempts and final validation

Initial focused compile found a mistaken catalogue accessor and test-only
Rect default; both corrected. The first automatic-frame test used 0.0625s
instead of the 120 BPM sixteenth interval of 0.125s; corrected. Initial
`make check` failed on manual-is-multiple-of, then on bool assertion,
derivable default and unnecessary unwrap. Corrected and reran. Native app
selection through CUA stalled and was interrupted without a browser activity;
the authorized standalone flag supplied a reproducible native framebuffer.
An initial screenshot showed an unsupported arrow glyph in the route label;
replaced it with text and captured again. After regression restoration all
gates and the final capture were rerun.

| Final command | Exit | Result |
|---|---:|---|
| `make check` | 0 | fmt, Clippy, 12 engine integration, 1 allocation, 21 UI tests |
| `make check-clap` | 0 | signed bundle, two instances, stereo in-place/separate |
| `make check-editor` | 0 | two Cocoa editors, hit testing, hide/destroy/reopen, stereo |
| `make app` | 0 | release app built and locally signed |
| `cargo run --locked -p harmonic-grid-engine --example rhythm_walk` | 0 | 17 frames, four decisions, DAC 63/127/255/254 |
| `cargo run --locked -- --study walk --rhythms --windowed --preview /private/tmp/hg-rhythm-patch-accepted-candidate.png` | 0 | native 1120×720 window; actual socket view inspected |

Rustc 1.100.1. Native image is the app framebuffer, default routes unpatched.
Its SHA-256 is 90498d07dfac7af83c8cac610d8bb547ae203acd9de792c1c1653c21628633c2.
All results are CC attestations pending independent CDC reproduction.
