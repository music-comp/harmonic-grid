# CC assignment — Slice 01 walking value

You are CC, OpenAI `gpt-6-luna`, high reasoning, explicitly selected by Duncan. CDC `/root/cdc` is the independent reviewer and design owner. Autonomous Mode covers Arc 01 only; implement this slice now, including tests, docs, self-review and scoped local commits. No substitutes, subagents, push, merge, PR, publication, installation or changes to other checkouts. Return to CDC when this slice is ready; do not begin slice 02 yourself.

## Intake and ownership

Source: `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/harmonic-walk`, branch `feat/harmonic-walk`, baseline `a1f49957`. mt-rs primary `release/0.10.x` and untracked `oth4/` are protected. Oxurack is read-only. Planning root: `/Users/oubiwann/lab/music-comp/harmonic-grid/.worktrees/planning/project01-generative-harmony/arc01-harmonic-walk/slice01-walking-value`. You own source mutations/index; CDC owns planning/index, except you may write this slice's `artifacts/cc-evidence.md`, `closing-report.md` and update row evidence as attested in `ledger.md`. Do not commit planning; notify CDC when ready. Every source commit uses `git commit --only` with an explicit list of the changed allowed files and both trailers from mt-rs AGENTS.md.

Required-full, before edits: this prompt; sibling `slice-plan.md` and `ledger.md`; source `AGENTS.md`; installed skills `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills/collaboration-framework/SKILL.md`, `engineering-methods/guides/07-implementation-prompt-authoring.md` (especially intake), `rust-guidelines/SKILL.md`; actual source `crates/mt/src/harmony/space.rs`, `common_practice.rs` and `mod.rs`, and existing `crates/mt/tests/harmonic_spaces.rs`.

Required-section: parent project plan “Authority and current preflight”; arc plan entire “Binding patch behavior” and “Acceptance and composition” for downstream constraints; installed `rust-guidelines/guides/02-api-design.md` API-02, API-06, API-20, API-23 and API-27; `software-design/guides/04-identity-and-equivalence.md` full. Installed skill root is the same absolute skills directory named above. Reference-only: other parent roadmap and prior Oxurack review. No structured-data inspection assignment. Load bounded reads and recover truncations. Record exact text extents/source state, conditional requirements, and a concise source-cited contract readback in `artifacts/cc-evidence.md` before dependent edits. Reading completion is attestation, not acceptance. If any manifest item is missing, resolve with CDC before affected work; coherent preflight permits implementation without another approval.

## Binding contract

Add `crates/mt/src/harmony/walk.rs`, reexport its public types from `harmony/mod.rs`. Exact public API:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WalkStep { pub from: usize, pub to: usize }
impl WalkStep { pub fn is_hold(self) -> bool; }

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum WalkError {
    MismatchedSpace { members: usize, vertices: usize },
    InvalidIndex { index: usize, len: usize },
    NotAdjacent { from: usize, to: usize },
}

#[derive(Debug, Clone)]
pub struct HarmonicWalk<S: HarmonicSpace> { /* private fields */ }
impl<S: HarmonicSpace> HarmonicWalk<S> {
    pub fn new(space: S, start: usize) -> Result<Self, WalkError>;
    pub fn space(&self) -> &S;
    pub fn start_index(&self) -> usize;
    pub fn current_index(&self) -> usize;
    pub fn current(&self) -> &S::Member;
    pub fn indices(&self) -> &[usize];
    pub fn steps(&self) -> &[WalkStep];
    pub fn choices(&self) -> &[usize];
    pub fn advance_to(&mut self, destination: usize) -> Result<WalkStep, WalkError>;
    pub fn hold(&mut self) -> WalkStep;
}
```

Sketch only, not compiled. `new` checks graph vertex count equals member length first, then checks start range (including empty catalogue). State starts with indices `[start]`, steps empty. `space` is immutable only. There is no space replacement or mutable member exposure. The fixed space provides relation semantics and preserves construction/spelling/occurrence identity; do not copy pitch sets into replacement members. `choices()` borrows `Graph::neighbors(current)` in existing ascending order. `advance_to` first rejects out-of-range (`InvalidIndex`), then requires a real edge (`NotAdjacent`, including current→current because this graph excludes self loops). Every rejection leaves all stored state unchanged. A success appends destination and `WalkStep{from,current_destination}` and returns that step. `hold` explicitly appends the same index and equal-endpoint step; its documentation says this is no graph edge. Length invariant: `indices.len() == steps.len()+1`; `steps[i] == (indices[i],indices[i+1])`. No RNG, GUI, MIDI, timing, gate decisions, implicit wrap or period detection.

Public types need useful Debug; named errors and `# Errors` define failure behavior (API-06/20/23). Borrow inspection views rather than clone (API-02); expose every intermediate occurrence (API-27 plus identity-and-equivalence). The type owns space because downstream UI must store it without self references. Deriving Clone is conditional on S:Clone and must not require Member:Clone for ordinary use. No arbitrary FromIterator/Extend: a path needs a space and checked adjacency. Serde is not promised this slice; preserve feature compilation without adding unchecked deserialization. Do not broaden existing traits merely to make this work.

## Recommended implementation sequence

1. Create the private invariant-owning walk and concrete error/step types. Use Graph's verified `vertex_count()` and `neighbors()`; same immutable owned graph makes indexing safe after validation. Keep the code small; graph already checks endpoints and sorted adjacency. Add focused doctest(s) at the public type and method contracts.
2. Add public integration tests `crates/mt/tests/harmonic_walk.rs`. Use `ChordSpace::from_edges` with repeated equal-content members as separate indices and nontrivial unordered input edges. Example fixture three equal C-major chord clones, edges `[(2,0),(1,0)]`, plus isolate index3 with another chord: choices at 0 exactly `[1,2]`, visits 0→2→0→1→hold yield `[0,2,0,1,1]`, four exact steps, original members reached by index. Distinguish a new occurrence from same content and ensure holds remain repeated visits. Test no history on initialization, empty space/start=len/usize::MAX error, malformed custom HarmonicSpace with graph/member cardinality mismatch, isolated current choices empty/hold, non-edge vs out-of-range variants and full state unchanged. Tests must use public API. Test move-to-current rejection separately from explicit hold. Add CommonPracticeSpace test Dm7 index1→Fmaj7 index3→Am7 index5→Fmaj7 index3→hold, preserving relation and original chord/recipe access through space.
3. Add `crates/mt/examples/harmonic_walk.rs`: caller constructs C Ionian sevenths/OneClassApart and applies explicitly supplied destinations/hold, printing labels plus ordered index/history inspection. No random or generated music/audio/MIDI. Add `docs/harmonic-walk.md` as the single task/how-to home: fresh Cargo project, local path dependency for this unreleased candidate, complete steps, expected output and how to inspect original member and relation, explicit failure/hold distinction, prediction variation. Link this lesson/example from README, `docs/examples.md`, and the library skill harmony guide. Preserve existing lessons; do not duplicate a long tutorial in README.
4. Run gates below, self-review actual diff and docs, then commit only the explicit allowed changed files. Preserve failed attempts and actual command outputs in evidence; no fabricated receipts or blanket claim based on a wrapper.

Local discretion: private storage/helper names and concise wording. You may improve recommendations while retaining exact observable API/behavior, explaining the source-grounded reason. Public contract, failure semantics or scope changes require CDC resolution before implementation.

Allowed source paths: `crates/mt/src/harmony/walk.rs`, `crates/mt/src/harmony/mod.rs`, `crates/mt/tests/harmonic_walk.rs`, `crates/mt/examples/harmonic_walk.rs`, `docs/harmonic-walk.md`, `README.md`, `docs/examples.md`, `docs/skills/library/guides/04-harmony-and-analysis.md`. Do not change versions, dependency manifests or unrelated code. If a gate exposes a baseline issue outside scope, report it; don't silently repair it.

## Verification and return

Run direct tools in the assigned worktree, all executable helpers Rust only (including probes/audits). Standard Git/Cargo/rustfmt/Clippy tools are permitted; no Python or shell-script implementations.

- `cargo fmt --all -- --check`
- `cargo test --workspace --locked` and `cargo test --workspace --all-features --locked`
- `cargo test -p music-comp-mt --no-default-features --locked`
- Six Clippy states matching Makefile lint: workspace default; workspace all-features; mt no-default; mt no-default+midi; mt no-default+serde; mt all-features, each `--all-targets --locked -- -D warnings`.
- `RUSTDOCFLAGS='-D warnings' cargo doc --workspace --all-features --no-deps --locked`
- `cargo run --locked -p music-comp-mt --example harmonic_walk`
- Fresh downstream Cargo consumer using local path dependency and documented API, default features (temp workspace allowed), verifying actual output.
- After source commit: `cargo package --workspace --all-features --locked` (no publication), inspect extracted package/readme/example links for changed surfaces. If existing package registry ordering prevents CLI verification, preserve exact failure and run the mt package extraction/build separately; do not claim full gate passed.

Return source hash, explicit changed-file list, per-row ledger accounting, exact commands/exits and meaningful test counts, risks and unrun checks. Write a row-walk `closing-report.md` naming current prompt, source commit, planning hash pending CDC commit, artifact inventory and bubble-up. Mark evidence attested/proposed-done only: CDC independent review closes rows. Send CDC the required-reading/readback reference and any deviations, then relinquish source/index mutation ownership while CDC reviews. Stay available for corrective follow-up, no next slice until issued.
