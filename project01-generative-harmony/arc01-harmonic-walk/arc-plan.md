# Arc 01 — Harmonic walk

Status: closed, independently accepted at HGd5c32cd7/mt-rs4fdcd42d with read-only Oxurackf1681f49. Authority: [project plan](../project-plan.md), through this arc only; execution has stopped at this endpoint.

Both slices are independently accepted. Fresh approved context `/root/cdc_composition` accepted whole composition and reconciliation at these exact hashes; see cdc-verification.md, closing-report.md and cdc-retrospective.md. Was: the fresh gate was pending at the assembled planning snapshot02a0a52. No active source mutation or next-arc execution authority remains.

Current input: slice01 independently accepted at mt-rs `4fdcd42d8403995258faa91d58588c58fd5420b2`; source and package/downstream use reproduced. Slice02 now owns only Harmonic Grid implementation, at `.worktrees/arc01/harmonic-grid` on `feat/arc01-harmonic-walk`. mt-rs candidate and Oxurack remain read-only.

Deliver an inspectable mt-rs walking value and the first working generative visual patch in the shared Harmonic Grid UI. The patch uses the real seeded Oxurack Turing Machine without its rack feature. A clock or manual pulse steps it; a low-bit gate holds or allows a move selected by the DAC byte. Current chord, choices, last move/hold, recent trace and pitch circle remain consistent.

## Slices

1. `slice01-walking-value`: own a fixed harmonic space with validated start, ordered original catalogue indices (including repeats), explicit holds and checked edge moves; public docs and a runnable consumer example. This is independently useful to Rust callers.
2. `slice02-generative-patch`: integrate the accepted walk with clock, seed restart, Turing Machine controls, optional gentle LFO, meaningful relation selector and live pitch circle in the existing shared UI. Preserve all four studies, standalone app and CLAP pass-through. Document reproducible sibling checkouts and validated local candidate revisions.

Dependencies: slice 02 consumes accepted slice 01. The original space retains its relation and member constructions. No period inference is promised. A worked locked-pattern fixture may explain a specific projected 56-pulse recurrence, with its precise configuration and limited scope, only if tested.

## Binding patch behavior

Default: C Ionian seventh chords, `OneClassApart`, Dm7 (catalogue index 1), seed 42, physical length 16, inversion probability q=.5, LFO off, initially stopped. For this relation byte <128 moves up a diatonic third (+2 degree indices modulo 7); byte ≥128 moves down (−2). Low gate holds. Other relations use ascending catalogue neighbours and `floor(byte*n/256)`; no choices holds. Show the actual policy and order. Relation/start/seed restart explicitly starts a new walk so history never falsely spans a replaced space. Probability/length/LFO edits affect subsequent pulses without rewinding RNG; lock is q=0 with modulation disabled while locked. Start/stop pauses/resumes without catch-up; manual step is one pulse and cannot double-step with automatic timing. Restart reconstructs the engine from the seed (Oxurack reset does not rewind RNG), clears clock/LFO phase and walk/trace to the selected start, and stops.

Clock is a visual/UI scheduler, not sample accurate or a CLAP host transport. LFO is pulse-time deterministic for manual/automatic equivalence and restart. Histories must be memory bounded in a long-running UI while mt-rs exposes complete finite caller-controlled walks; use an explicit session limit with stopped state before loss of data, or bounded recent display plus a well-defined windowed walk, documenting the policy.

## Acceptance and composition

See sibling ledger. CDC reviews each slice at its exact source commit and independently reruns real gates. A fresh approved CDC context reviews composition at the arc candidate. Local reviewable commits are the delivery state; integration to default branches and publishing remain outside authorization. Retrospectives are required at both slice closes and arc close.

## Version History

- v1.0, 2026-12-31: Arc opened with two usable increments and all performance work held for a later arc.
- v1.1, 2026-12-31: Slice01 closed without API/scope changes. Package navigation required one tested crate-local symlink to the canonical lesson; preserved correction01 and independent extraction verify it. HG implementation worktree isolated for reproducible sibling inputs before slice02. No structural slice change required.
- v1.2, 2026-12-31: Slice02 accepted at d5c32cd7 after real engine/input/visual repairs and independent native/portable-clone reproduction. All11 child rows done, both retrospectives complete. Composition gate remains explicit; no capability/slice structure change or future performance authorization.
- v1.3, 2026-12-31: Fresh CDC composition gate accepted A3/A4 after independent25-test/native/ordinary-clone/image reproduction and scoped locked-pattern observation. All four arc rows done; all child/arc findings and retrospectives reconciled. Closed Arc01 and bubbled the delivered visual capability to the project; Arc02 remains unopened.
