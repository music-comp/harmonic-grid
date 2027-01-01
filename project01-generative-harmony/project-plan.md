---
project: project01-generative-harmony
status: awaiting-authorization
depends-on: [mt-rs harmonic spaces, Oxurack Turing Machine engine]
blocks: []
related: [Oxurack, mt-rs, Harmonic Grid studies]
---

# Generative harmony

Deliver inspectable generative harmony in Harmonic Grid, with reusable music theory values in mt-rs. The first usable result is a silent visual patch: clock → seeded Turing Machine → harmonic walk → pitch circle. The walk retains catalogue identity, relation and ordered history; pitch content is a view of the current original member.

## Roadmap and boundaries

| Arc | Capability and delivery home | Inputs | Status |
|---|---|---|---|
| 01 — Harmonic walk | First-class walk in mt-rs plus a working shared standalone/CLAP visual patch in Harmonic Grid | mt-rs `a1f49957`, Oxurack `f1681f49`, Harmonic Grid `910a4de` | closed; accepted mt-rs4fdcd42d and HGd5c32cd7 |
| 02 — Performance | MIDI output and explicit voice-leading ownership | accepted Arc 01; separate Operator design/authorization | future, unopened |

Project DoD includes the eventual performance boundary, so closing Arc 01 does not close the project. Arc 01 excludes MIDI output, audio generation, host transport, patch serialization, generalized graph editing, OTH comparison, installation, and changes to Oxurack or Bitwig. Old studies and stereo CLAP pass-through must remain usable.

Current endpoint: Arc01 is closed after independent slice acceptance and fresh composition review by `/root/cdc_composition`; see arc01-harmonic-walk/cdc-verification.md and closing-report.md. No active implementation assignment remains. Arc02 is unopened and requires separate Operator design/authorization; project performance and final Operator DoD gates remain open/deferred as recorded in the project ledger.

## Authority and current preflight

Duncan explicitly authorized creating the plan in the new repository's planning branch/worktree and implementing the whole first arc in Autonomous Mode, including review, remediation, local commits and closure. He selected OpenAI GPT-6.1 Sol, high reasoning, for CDC coordination/planning/verification and GPT-6 Luna, high reasoning, for CC implementation. No substitutions. Requested settings are applied through contributor dispatch; unreported backend identity is not invented.

CDC `/root/cdc` owns planning/index and design judgment; CC `/root/cdc/cc` owns the active implementation worktree/index while assigned. Two-contributor workflow, `cdc-verification.md` per slice, with a fresh approved CDC context for independent arc composition. CDC does not author substantive implementation repairs. Pause only for material ambiguity, exhausted five-iteration budget, unavailable approved configuration or unresolved Operator decisions. No push, merge, PR, publication or deployment; no external pipeline is triggered by local commits.

Planning: Harmonic Grid orphan `planning`, `.worktrees/planning`, canonical project/arc/slice layout. Current implementation: Harmonic Grid `.worktrees/arc01/harmonic-grid` on `feat/arc01-harmonic-walk`, with ordinary sibling dependency aliases `mt-rs` and `oxurack`; mt-rs `.worktrees/harmonic-walk` on `feat/harmonic-walk`. Was: the HG feature branch was initially created in the primary checkout; before edits it was moved to the isolated worktree, and primary HG restored to untouched main. Preserve mt-rs primary `release/0.10.x` and its untracked `oth4/`; Oxurack main is read-only. Portable dependency wiring must use reproducible local checkouts, never absolute machine paths or an unpublished remote Git revision.

Evidence: per-scale ledgers, preserved CC prompts, closing reports, independent verification and CDC retrospectives. Supporting artifacts are optional and must serve a concrete evidence need. Initial source inspection matches the above baselines; Harmonic Grid was clean, mt-rs primary had only `oth4/`. Source branches/worktrees must be revalidated at every handoff.

## Version History

- v1.0, 2026-12-31: Initial roadmap and Arc 01 authority recorded from Duncan's approval. Layout follows the explicitly requested planning branch/worktree and canonical defaults.
- v1.1, 2026-12-31: Slice01 integration preparation isolated HG in a portable sibling-checkout layout while preserving both primary checkouts. Slice01 accepted at mt-rs4fdcd42d; this local source candidate is the slice02 input.
- v1.2, 2026-12-31: Arc01 closed at mt-rs4fdcd42d/HGd5c32cd7 after all11 child rows and fresh composition gates were accepted. Both child and arc retrospectives complete; no structural roadmap change or silent drop. Project now awaits separate performance design/authorization; no next arc opened.
