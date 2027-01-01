# Slice02 ledger

| ID | Criterion | Status | Evidence |
|---|---|---|---|
| V1 | Bounded RootPosition/Close/Open target voicings use actual mt-rs minimum movement, explicit octave candidates, deterministic ties, stable IDs and immutable prepared tables | done | CDC reproduced exhaustive default-window candidate/owner-ranked transition/assignment tests and malformed-register/start/frame atomicity at8b1ec0c0; cdc-verification.md |
| V2 | Target/current/waiting lanes resolve after harmony and independently adopt latest targets without obsolete intermediate moves or articulation-induced adoption | done | CDC reproduced exact delayed bass/legato/skip/per-lane/fanout/default recovery and shared/crossed lane identities through actual engine/table fixtures; cdc-verification.md |
| V3 | Runtime voicing/adoption/snapshot paths allocate/deallocate nothing and cannot drift outside the chosen register; full locked-cycle observations are correctly bounded/reported | done | CDC guarded4000 voiced ticks+detecting control,21mode/window combinations through112decisions and exact56/112 targets; bounded observations, no whole-voicing period claim |
| V4 | Shared UI and runnable lesson expose target vs realised pitches/stable voice IDs/modes/register/waiting clearly without pretending notes/gates were emitted; prior workflows and native gates remain green | done | CDC43 tests, four native gates, both examples/docs, actual own framebuffer identical to artifacts/voices.png; cdc-verification.md |

CDC independently accepted V1–V4 at8b1ec0c08e5f24585f64523beb7da5ee1f02a26d. CC proposed evidence/failed attempts remain in closing-report.md and artifacts/cc-evidence.md. No arc/host/listening gate closes with this silent slice. Source/index is available for the next CDC-issued assignment.
