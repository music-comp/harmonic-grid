# Slice 01 — First-class walking value

Status: closed, independently accepted at `4fdcd42d8403995258faa91d58588c58fd5420b2`; see cdc-verification.md and cdc-retrospective.md. Source baseline mt-rs `a1f49957`; worktree `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/harmonic-walk`, branch `feat/harmonic-walk`. CC relinquished source/index after return; this accepted input is read-only for slice02. CDC owns planning/index. Outcome is an additive, independently useful Rust API, docs and runnable example at a local candidate commit.

The existing `HarmonicSpace` graph preserves catalogue indices and ascending neighbours but has no walking value. Add an owned `HarmonicWalk<S: HarmonicSpace>`: space cannot be swapped or mutably accessed, preserving the relation and original members for the whole walk. Keep start and every destination including holds; validate explicit moves before mutation. No MIDI/GUI/RNG dependency and no period claim.

Binding public surface and worked recipe are in the active prompt. Owned space avoids a self-referential Harmonic Grid model; whole-walk cloning is optional. A walk is a validated path, not an arbitrary collection, so unconstrained `Extend`/`FromIterator` would violate its invariant and are inappropriate. Complete finite history is caller controlled; UI resource limits are owned by slice 02.

Artifacts: `artifacts/cc-evidence.md` records reading intake, source checks, exact commands/results and limitations; it serves independent review and preserves failed attempts without another reporting layer. Public how-to belongs in `docs/harmonic-walk.md`, not planning. No close documents are prefilled.

Verification: public integration tests distinguish identity from equal pitch content, order/repeats, hold from edge, invalid versus non-adjacent movement and atomic error behavior. Run documented example, default/all-features/no-default tests, six-state Clippy matrix, warning-free rustdoc, formatting and workspace package extraction; CDC independently reproduces affected checks. Source API and graph methods were inspected at baseline. Relevant Rust API and software-design guides support owned invariant boundary, concrete errors and preserved multiplicity. Author readiness: source-grounded, design-complete, executable, falsifiable and coherent; no unresolved binding choices.

## Assignment history

- Initial `cc-prompt.md`, 2026-12-31, no predecessor: superseded for completion by iteration01; implementation/precommit gates attested, package navigation gap found before commit.
- `cc-prompt-iteration01.md`, 2026-12-31, predecessor `cc-prompt.md`: accepted. One crate-local symlink exposes the canonical root lesson at the packaged README-relative path; all original obligations retained. Current assignment: iteration01 completed, no active CC source mutation authority.
