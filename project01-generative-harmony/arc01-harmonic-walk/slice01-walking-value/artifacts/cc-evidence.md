# CC evidence — Slice 01

## Intake before implementation

Assignment: cc-prompt.md at planning d369ca1. Source worktree harmonic-walk, feat/harmonic-walk, clean at a1f49957bfe28f40a1404d5abdafc0efb839fd08 (git status and rev-parse).

Required prose loaded in full in bounded reads: cc-prompt.md, slice-plan.md, ledger.md, source AGENTS.md, collaboration-framework/SKILL.md (1–635), engineering-methods/guides/07-implementation-prompt-authoring.md (1–571), rust-guidelines/SKILL.md (1–611), software-design/guides/04-identity-and-equivalence.md (1–104). Source files space.rs, common_practice.rs, mod.rs and tests/harmonic_spaces.rs read in full at baseline. Project plan Authority and current preflight and arc plan Binding patch behavior and Acceptance and composition read in full. Rust API guide sections API-02, 06, 20, 23, 27 read. No structured-data queries assigned. No conditional inputs specified; other roadmap and Oxurack review are reference-only.

Readback: W1 fixes the owned space and validates vertex/member lengths before start bounds. W2 keeps original indexed members and all visits, including equal-content distinct indices and explicit holds. W3 checks bounds before adjacency, rejects self moves, and leaves history unchanged on error. Graph neighbors already provide sorted choices. API-02 supports borrowed views, API-06/20/23 require informative Debug, documented contracts and typed errors, API-27 and identity-and-equivalence require retaining intermediate occurrences. W4 supplies a runnable caller and single how-to with linked navigation. W5 requires the full specified feature, lint, doc, consumer and package gates. Only seven named source paths are authorized; source commits use --only and both trailers. No RNG, MIDI, UI, serialization promise, trait widening or later slice work. CDC owns acceptance and planning commits.

Reading and interpretation are CC attestations, subject to CDC review.

## Iteration 01 intake before repair

Read cc-prompt-iteration01.md in full, current slice-plan.md and ledger.md in full, and retained the initial prompt's binding scope and verification sections. Planning assignment at 9f3cbd7; source still uncommitted on feat/harmonic-walk at a1f49957. The initial allowed list contains eight paths (the earlier message's count of seven was a counting error).

Readback: package listing showed README and example but omitted the root lesson, so the relative link failed at the package boundary. Iteration 01 authorizes exactly one extra path, a crate-local symlink to the canonical lesson. Verify Cargo lists and extracts it, compare bytes and run the extracted example. Retain precommit gates for unchanged executable code. Stop and report if Cargo cannot dereference it. CDC owns acceptance.

## Execution and self-review

Source commit 4fdcd42d8403995258faa91d58588c58fd5420b2, branch feat/harmonic-walk, clean after commit. Initial implementation followed the binding API. Owned space retains original member references. Tests cover equal-content distinct indices, ordered moves and holds, isolates, invalid starts, malformed space and atomic rejection. The CommonPracticeSpace test checks degree identity and relation. No trait or dependency changes.

Initial `cargo test --locked -p music-comp-mt --test harmonic_walk` exited 101 with E0369 because Graph lacks PartialEq. The test snapshot was corrected to compare every adjacency list. The same command then exited 0, 5 passed. This is a test-only repair.

Before iteration 01, `cargo package -p music-comp-mt --list --allow-dirty --locked` exited 0 and listed README.md and examples/harmonic_walk.rs but omitted docs/harmonic-walk.md. After the authorized symlink, the same command exited 0 and included docs/harmonic-walk.md. The new path is crates/mt/docs/harmonic-walk.md → ../../../docs/harmonic-walk.md. The canonical lesson remains root docs/harmonic-walk.md.

### Required precommit gates

| Command | Exit | Result |
|---|---:|---|
| `cargo fmt --all -- --check` | 0 | Passed |
| `cargo test --workspace --locked` | 0 | 1230 passed across 27 groups |
| `cargo test --workspace --all-features --locked` | 0 | 1230 passed across 27 groups |
| `cargo test -p music-comp-mt --no-default-features --locked` | 0 | 1125 passed across 24 groups |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | Passed |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | 0 | Passed |
| `cargo clippy -p music-comp-mt --no-default-features --all-targets --locked -- -D warnings` | 0 | Passed |
| `cargo clippy -p music-comp-mt --all-targets --no-default-features --features midi --locked -- -D warnings` | 0 | Passed |
| `cargo clippy -p music-comp-mt --all-targets --no-default-features --features serde --locked -- -D warnings` | 0 | Passed |
| `cargo clippy -p music-comp-mt --all-features --all-targets --locked -- -D warnings` | 0 | Passed |
| `RUSTDOCFLAGS='-D warnings' cargo doc --workspace --all-features --no-deps --locked` | 0 | Passed |
| `cargo run --locked -p music-comp-mt --example harmonic_walk` | 0 | Passed |

Counts were confirmed by separate --quiet runs of the three test commands, each exit 0. Fresh downstream consumer in /private/tmp/harmonic-walk-consumer used the documented path dependency and code. `cargo run --offline` exited 0 and printed 3: F, 5: A, 3: F on separate lines. No source dependency manifest was changed.

### Postcommit package gates

`cargo package --workspace --all-features --locked` exited 0. Cargo packaged 222 files for mt and 12 for CLI and verified both. CLI resolved mt through Cargo's temporary package registry. No publication occurred.

`ls -l target/package/music-comp-mt-0.9.0/docs/harmonic-walk.md target/package/music-comp-mt-0.9.0/README.md` exited 0; both extracted files are regular files. `grep -n -A 2 'Walk through a harmonic space' target/package/music-comp-mt-0.9.0/README.md` exited 0 and showed the relative docs/harmonic-walk.md link. `cmp docs/harmonic-walk.md target/package/music-comp-mt-0.9.0/docs/harmonic-walk.md` exited 0. From the extracted mt package, `cargo run --locked --example harmonic_walk` exited 0 and printed start D index 1, choices [3, 6], moves 1→3 F, 3→5 A, 5→3 F, hold 3→3, indices [1, 3, 5, 3, 3], four steps and OneClassApart.

### Source scope

- README.md
- crates/mt/src/harmony/mod.rs
- crates/mt/src/harmony/walk.rs
- crates/mt/tests/harmonic_walk.rs
- crates/mt/examples/harmonic_walk.rs
- crates/mt/docs/harmonic-walk.md (symlink)
- docs/harmonic-walk.md
- docs/examples.md
- docs/skills/library/guides/04-harmony-and-analysis.md

All precommit executable gates retained after the symlink-only correction. `git diff --cached --check` exited 0 before commit. Both attribution trailers are present. No unrun assigned gates. Complete walk history grows with caller actions; UI resource policy belongs to slice 02. CDC independently reviews and disposes the rows.

